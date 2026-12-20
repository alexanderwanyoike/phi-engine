use phi_asset::{AssetPath, AssetServer, Handle, LoadState};
use phi_core::World;
use serde::{Deserialize, Serialize};

use crate::{CubeMap, CubeMapPath, SceneError};

/// The prefiltered sky light cubes of a scene, as the glTF IBL Sampler writes them: a Lambertian
/// cube and a GGX cube with mip levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkyLightFile<T = CubeMapPath> {
    pub diffuse: T,
    pub specular: T,
}

impl SkyLightFile {
    pub fn asset_paths(&self) -> [AssetPath; 2] {
        [
            self.diffuse.asset_path().clone(),
            self.specular.asset_path().clone(),
        ]
    }

    /// The handles of the two cubes, also of a cube that still loads.
    pub(crate) fn resolve(
        &self,
        world: &mut World,
    ) -> Result<SkyLightFile<Handle<CubeMap>>, SceneError> {
        Ok(SkyLightFile {
            diffuse: self.diffuse.resolve(world)?,
            specular: self.specular.resolve(world)?,
        })
    }

    pub(crate) fn load(
        &self,
        world: &mut World,
    ) -> Result<SkyLightFile<Handle<CubeMap>>, SceneError> {
        Ok(SkyLightFile {
            diffuse: loaded(&self.diffuse, world)?,
            specular: loaded(&self.specular, world)?,
        })
    }
}

/// A cube that failed to load passes, because the wait of the scene load gives its error.
fn loaded(path: &CubeMapPath, world: &mut World) -> Result<Handle<CubeMap>, SceneError> {
    let handle = path.resolve(world)?;
    let loading = world
        .get_resource::<AssetServer>()
        .is_some_and(|server| server.handle_state(handle) == Some(LoadState::Loading));
    if loading {
        return Err(SceneError::AssetNotReady(path.asset_path().to_string()));
    }
    Ok(handle)
}

impl SkyLightFile<Handle<CubeMap>> {
    pub(crate) fn to_file(self, world: &World) -> Result<SkyLightFile, SceneError> {
        let server = world.get_resource::<AssetServer>();
        Ok(SkyLightFile {
            diffuse: CubeMapPath::from_runtime(self.diffuse, server)?,
            specular: CubeMapPath::from_runtime(self.specular, server)?,
        })
    }
}
