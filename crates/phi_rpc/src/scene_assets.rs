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
    wait_for_assets(world, paths)
}

/// Loads the paths and their links, and waits until each load ends.
pub(crate) fn wait_for_assets(
    world: &mut World,
    paths: impl IntoIterator<Item = phi_asset::AssetPath>,
) -> Result<(), String> {
    let mut paths = paths.into_iter().peekable();
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return if paths.peek().is_none() {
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

/// Waits as `wait_for_assets` does, and gives the error of the first path that failed to load.
pub(crate) fn wait_for_loaded_assets(
    world: &mut World,
    paths: &[phi_asset::AssetPath],
) -> Result<(), String> {
    use phi_asset::LoadState;
    wait_for_assets(world, paths.iter().cloned())?;
    let Some(server) = world.get_resource::<AssetServer>() else {
        return Ok(());
    };
    match paths.iter().find_map(|path| match server.state(path) {
        Some(LoadState::Failed(error)) => Some(error.to_string()),
        _ => None,
    }) {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

pub(crate) fn wait_for_animation_source(
    world: &mut World,
    source: &phi_scene::ModelPath,
) -> Result<(), String> {
    use phi_asset::LoadState;
    match wait_for_asset(world, source.asset_path())? {
        Some(LoadState::Ready | LoadState::Failed(_)) => Ok(()),
        _ => Err(phi_scene::AnimationError::SourceNotReady(source.to_string()).to_string()),
    }
}

/// Loads `path` and its links, and waits until the load ends. A path that is ready or failed
/// does not wait. Gives the state after the wait, or `None` when the world has no asset store.
pub(crate) fn wait_for_asset(
    world: &mut World,
    path: &phi_asset::AssetPath,
) -> Result<Option<phi_asset::LoadState>, String> {
    use phi_asset::LoadState;
    let Some(server) = world.get_resource_mut::<AssetServer>() else {
        return Ok(None);
    };
    if let Some(state @ (LoadState::Ready | LoadState::Failed(_))) = server.state(path) {
        return Ok(Some(state.clone()));
    }
    server.hold([path.clone()]);
    let result = server.complete_held().map_err(|error| error.to_string());
    let state = server.state(path).cloned();
    sync_loading_pause(world);
    result?;
    Ok(state)
}
