use std::collections::BTreeMap;

use phi_asset::{
    AssetDependencies, AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext,
};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    GameMaterial, GameShaderSource, MaterialKind, MaterialParams, MaterialPass, PassCull,
    TextureFileLink,
};

pub struct GameMaterialLoader;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindField {
    Mesh,
    Screen,
    Sky,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialFields {
    kind: KindField,
    stage: Option<crate::ScreenStage>,
    passes: Option<Vec<PassFields>>,
    #[serde(flatten)]
    source: ShaderFields,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PassFields {
    #[serde(default)]
    cull: PassCull,
    #[serde(flatten)]
    source: ShaderFields,
}

#[derive(Deserialize)]
struct ShaderFields {
    shader: String,
    #[serde(default)]
    params: BTreeMap<String, Value>,
}

pub(crate) struct MaterialSource {
    pub(crate) kind: MaterialKind,
    shader: AssetPath,
    passes: Vec<(AssetPath, PassCull)>,
    params: MaterialParams<TextureFileLink>,
}

pub(crate) fn material_source(
    bytes: &[u8],
    path: &AssetPath,
) -> Result<MaterialSource, AssetError> {
    let error = |cause: String| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Material,
        cause,
    };
    let mut parser = serde_json::Deserializer::from_slice(bytes);
    let fields: MaterialFields =
        serde_path_to_error::deserialize(&mut parser).map_err(|cause| {
            if cause.path().iter().next().is_none() {
                return error(cause.into_inner().to_string());
            }
            let path = cause.path().to_string();
            error(format!("{path}: {}", cause.into_inner()))
        })?;
    let kind = match fields.kind {
        KindField::Mesh | KindField::Sky if fields.stage.is_some() => {
            return Err(error("only a screen material can set stage".into()))
        }
        KindField::Screen | KindField::Sky if fields.passes.is_some() => {
            return Err(error("only a mesh material can set passes".into()))
        }
        KindField::Mesh => MaterialKind::Mesh,
        KindField::Screen => MaterialKind::Screen(fields.stage.unwrap_or_default()),
        KindField::Sky => MaterialKind::Sky,
    };
    let shader_path = |name: &str| {
        let shader = AssetPath::new(name).map_err(|cause| error(cause.to_string()))?;
        if !GameShaderSource::is_shader_file(&shader) {
            return Err(error(format!(
                "shader needs a WESL file in assets/, such as assets/shaders/stone.wesl. It is {shader}"
            )));
        }
        Ok(shader)
    };
    let shader = shader_path(&fields.source.shader)?;
    let mut passes = Vec::new();
    let mut values = fields.source.params;
    for pass in fields.passes.unwrap_or_default() {
        passes.push((shader_path(&pass.source.shader)?, pass.cull));
        for (name, value) in pass.source.params {
            if values.get(&name).is_some_and(|previous| previous != &value) {
                return Err(error(format!(
                    "parameter '{name}' has different values in the same material"
                )));
            }
            values.insert(name, value);
        }
    }
    let params = values
        .into_iter()
        .map(|(name, raw)| {
            let value = serde_json::from_value(raw).map_err(|cause| {
                error(format!("invalid value for parameter '{name}' ({cause})"))
            })?;
            Ok((name, value))
        })
        .collect::<Result<_, AssetError>>()?;
    Ok(MaterialSource {
        kind,
        shader,
        passes,
        params,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MaterialShaderUse {
    Mesh,
    Pass,
    Screen,
    Sky,
}

impl GameMaterialLoader {
    /// Includes each pass, even when the mesh uses the same shader.
    pub fn shaders(
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<impl Iterator<Item = (AssetPath, MaterialShaderUse)>, AssetError> {
        let source = material_source(bytes, path)?;
        let kind = match source.kind {
            MaterialKind::Mesh => MaterialShaderUse::Mesh,
            MaterialKind::Screen(_) => MaterialShaderUse::Screen,
            MaterialKind::Sky => MaterialShaderUse::Sky,
        };
        Ok(std::iter::once((source.shader, kind)).chain(
            source
                .passes
                .into_iter()
                .map(|(file, _)| (file, MaterialShaderUse::Pass)),
        ))
    }
}

impl AssetLoader for GameMaterialLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["mat"]
    }

    fn dependencies(&self, bytes: &[u8], path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(self.discover_dependencies(bytes, path)?.bytes)
    }

    fn discover_dependencies(
        &self,
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<AssetDependencies, AssetError> {
        let source = material_source(bytes, path)?;
        let links = source
            .params
            .values()
            .filter_map(|value| value.texture()?.image_path().cloned())
            .collect();
        Ok(AssetDependencies {
            bytes: std::iter::once(source.shader)
                .chain(source.passes.into_iter().map(|(path, _)| path))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect(),
            links,
        })
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let MaterialSource {
            kind,
            shader: path,
            passes,
            params,
        } = material_source(bytes, context.path())?;
        let read = |path: &AssetPath| {
            let bytes = dependencies.get(path).ok_or_else(|| AssetError::Missing {
                path: path.to_string(),
            })?;
            GameShaderSource::from_bytes(path, bytes)
        };
        let shader = read(&path)?;
        let passes = passes
            .into_iter()
            .map(|(path, cull)| {
                Ok(MaterialPass {
                    shader: read(&path)?,
                    cull,
                })
            })
            .collect::<Result<_, AssetError>>()?;
        let params = params
            .into_iter()
            .map(|(name, value)| {
                let value = value.try_map_texture(|link| match link {
                    TextureFileLink::Image(path) => context
                        .linked_asset(path.asset_path())
                        .map(TextureFileLink::Image),
                    TextureFileLink::Render(name) => Ok(TextureFileLink::Render(name)),
                })?;
                Ok((name, value))
            })
            .collect::<Result<_, AssetError>>()?;
        context.set_asset(GameMaterial {
            kind,
            path: context.path().clone(),
            shader,
            params,
            passes,
        });
        Ok(())
    }
}
