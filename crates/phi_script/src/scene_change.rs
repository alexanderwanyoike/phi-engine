use phi_asset::{sync_loading_pause, AssetServer};
use phi_core::World;
use phi_scene::{PrefabLibrary, PrefabPlacementError, SceneDocument};

/// The scene that the scripts asked for stays pending until its assets are ready.
pub(crate) struct SceneChange {
    pub scene: SceneDocument,
    pub path: String,
    requested: bool,
}

impl SceneChange {
    pub fn new(scene: SceneDocument, path: String) -> Self {
        Self {
            scene,
            path,
            requested: false,
        }
    }

    pub fn request_assets(&mut self, world: &mut World) -> Result<(), PrefabPlacementError> {
        if !self.requested {
            let paths = self
                .scene
                .asset_paths(world.resource_or_default::<PrefabLibrary>())?;
            if !paths.is_empty() {
                world.resource_or_default::<AssetServer>().hold(paths);
            }
            self.requested = true;
            sync_loading_pause(world);
        }
        Ok(())
    }

    pub fn ready(&mut self, world: &mut World) -> Result<bool, PrefabPlacementError> {
        self.request_assets(world)?;
        Ok(!world
            .get_resource::<AssetServer>()
            .is_some_and(AssetServer::is_holding))
    }
}
