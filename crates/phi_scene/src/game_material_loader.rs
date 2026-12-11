use std::collections::BTreeMap;

use phi_asset::{
    AssetDependencies, AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext,
};
use serde::Deserialize;
use serde_json::Value;

use crate::{GameMaterial, GameShaderSource, MaterialParams, TextureFileLink};

pub struct GameMaterialLoader;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum MaterialKind {
    Mesh,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialFields {
    #[serde(rename = "kind")]
    _kind: MaterialKind,
    shader: String,
    #[serde(default)]
    params: BTreeMap<String, Value>,
}

struct MaterialSource {
    shader: AssetPath,
    params: MaterialParams<TextureFileLink>,
}

fn material_source(bytes: &[u8], path: &AssetPath) -> Result<MaterialSource, AssetError> {
    let error = |cause: String| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Material,
        cause,
    };
    let fields: MaterialFields =
        serde_json::from_slice(bytes).map_err(|cause| error(cause.to_string()))?;
    let shader = AssetPath::new(&fields.shader).map_err(|cause| error(cause.to_string()))?;
    if !GameShaderSource::is_shader_file(&shader) {
        return Err(error(format!(
            "shader needs a WESL file in assets/, such as assets/shaders/stone.wesl. It is {shader}"
        )));
    }
    let params = fields
        .params
        .into_iter()
        .map(|(name, raw)| {
            let value = serde_json::from_value(raw).map_err(|cause| {
                error(format!("invalid value for parameter '{name}' ({cause})"))
            })?;
            Ok((name, value))
        })
        .collect::<Result<_, AssetError>>()?;
    Ok(MaterialSource { shader, params })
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
            bytes: vec![source.shader],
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
            shader: path,
            params,
        } = material_source(bytes, context.path())?;
        let bytes = dependencies.get(&path).ok_or_else(|| AssetError::Missing {
            path: path.to_string(),
        })?;
        let shader = GameShaderSource::from_bytes(&path, bytes)?;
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
        context.set_asset(GameMaterial::new(context.path().clone(), shader, params));
        Ok(())
    }
}
