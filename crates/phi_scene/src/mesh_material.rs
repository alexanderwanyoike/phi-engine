use crate::{GameMaterial, MaterialParams, SceneError, TextureFileLink, TextureLink};
use std::sync::Arc;

use phi_asset::Handle;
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
        crate::material_params::params_to_file(world, params)
    }
}
