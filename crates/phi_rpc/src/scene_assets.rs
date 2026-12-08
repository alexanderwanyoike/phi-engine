use std::time::Duration;

use phi_asset::{sync_loading_pause, AssetServer, WaitError};
use phi_core::World;
use phi_scene::{PrefabLibrary, SceneDocument};

pub(crate) fn wait_for_scene_assets(
    world: &mut World,
    scene: &SceneDocument,
) -> Result<(), String> {
    let paths = scene
        .asset_paths(world.resource_or_default::<PrefabLibrary>())
        .map_err(|error| error.to_string())?;
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return if paths.is_empty() {
            Ok(())
        } else {
            Err("the game has no asset store".into())
        };
    };
    server.hold(paths);
    match server.wait_held(Duration::from_secs(30)) {
        Ok(()) | Err(WaitError::Failed(_)) => {}
        Err(error) => return Err(error.to_string()),
    }
    sync_loading_pause(world);
    Ok(())
}
