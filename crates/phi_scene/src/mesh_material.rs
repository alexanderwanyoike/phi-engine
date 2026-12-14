use crate::{
    GameMaterial, MaterialParams, RenderTextures, SceneError, TextureFileLink, TextureLink,
};
use std::sync::Arc;

use phi_asset::{AssetServer, Handle};
use phi_core::World;

/// Parameter overrides on one mesh. The values belong to its selected material file.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshMaterialParams {
    file: Option<Handle<GameMaterial>>,
    params: Arc<MaterialParams<TextureLink>>,
}

impl MeshMaterialParams {
    pub fn new(file: Option<Handle<GameMaterial>>, params: MaterialParams<TextureLink>) -> Self {
        Self {
            file,
            params: Arc::new(params),
        }
    }

    pub fn for_file(
        &self,
        file: Option<Handle<GameMaterial>>,
    ) -> Option<&Arc<MaterialParams<TextureLink>>> {
        (file == self.file).then_some(&self.params)
    }

    pub(crate) fn to_file(
        &self,
        world: &World,
        file: Option<Handle<GameMaterial>>,
    ) -> Result<MaterialParams<TextureFileLink>, SceneError> {
        let Some(params) = self.for_file(file) else {
            return Ok(MaterialParams::new());
        };
        let server = world.get_resource::<AssetServer>();
        let empty = RenderTextures::default();
        let textures = world.get_resource::<RenderTextures>().unwrap_or(&empty);
        params
            .iter()
            .map(|(name, value)| {
                let value = value.clone().try_map_texture(|link| {
                    TextureFileLink::from_runtime(link, server, textures)
                })?;
                Ok((name.clone(), value))
            })
            .collect()
    }
}
