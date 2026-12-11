use phi_asset::{AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext};
use serde::Deserialize;

use crate::{GameMaterial, GameShaderSource};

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
}

fn shader_path(bytes: &[u8], path: &AssetPath) -> Result<AssetPath, AssetError> {
    let error = |cause: String| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Material,
        cause,
    };
    let fields: MaterialFields =
        serde_json::from_slice(bytes).map_err(|cause| error(cause.to_string()))?;
    let shader = AssetPath::new(&fields.shader).map_err(|cause| error(cause.to_string()))?;
    if shader.kind() != Ok(AssetKind::Shader) || shader.label().is_some() {
        return Err(error(format!(
            "shader needs a WESL file in assets/, such as assets/shaders/stone.wesl. It is {shader}"
        )));
    }
    Ok(shader)
}

impl AssetLoader for GameMaterialLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["mat"]
    }

    fn dependencies(&self, bytes: &[u8], path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(vec![shader_path(bytes, path)?])
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let path = shader_path(bytes, context.path())?;
        let bytes = dependencies.get(&path).ok_or_else(|| AssetError::Missing {
            path: path.to_string(),
        })?;
        let shader = GameShaderSource::from_bytes(&path, bytes)?;
        context.set_asset(GameMaterial::new(context.path().clone(), shader));
        Ok(())
    }
}
