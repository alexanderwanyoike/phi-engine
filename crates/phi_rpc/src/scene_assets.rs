use phi_asset::{sync_loading_pause, AssetServer};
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
    server.complete_held().map_err(|error| error.to_string())?;
    sync_loading_pause(world);
    Ok(())
}

pub(crate) fn wait_for_animation_source(
    world: &mut World,
    source: &phi_scene::ModelPath,
) -> Result<(), String> {
    use phi_asset::LoadState;
    use phi_scene::Model;
    let path = source.asset_path();
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return Err(phi_scene::AnimationError::SourceNotReady(source.to_string()).to_string());
    };
    match server.state(path) {
        Some(LoadState::Ready | LoadState::Failed(_)) => return Ok(()),
        Some(LoadState::Loading) => {
            let handle = server
                .load::<Model>(&source.to_string())
                .map_err(|error| error.to_string())?;
            if server.assets::<Model>().get(handle).is_some() {
                return Ok(());
            }
        }
        None => {}
    }
    server.hold([path.clone()]);
    let result = server.complete_held().map_err(|error| error.to_string());
    let state = server.state(path).cloned();
    sync_loading_pause(world);
    result?;
    match state {
        Some(LoadState::Ready) => Ok(()),
        Some(LoadState::Failed(error)) => Err(error.to_string()),
        _ => Err(phi_scene::AnimationError::SourceNotReady(source.to_string()).to_string()),
    }
}
