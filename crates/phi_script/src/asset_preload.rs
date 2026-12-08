use std::collections::BTreeSet;

use phi_asset::{sync_loading_pause, AssetPath, AssetPathError, AssetServer};
use phi_core::World;
use phi_scene::{PrefabLibrary, PrefabLibraryError, ProjectPath};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AssetPreloadError {
    #[error(transparent)]
    Asset(#[from] AssetPathError),
    #[error(transparent)]
    Prefab(#[from] PrefabLibraryError),
    #[error("{0}: preload needs an asset or prefab file path without a label")]
    InvalidPath(String),
}

pub(crate) fn preload(world: &mut World, paths: Vec<String>) -> Result<(), AssetPreloadError> {
    let mut assets = BTreeSet::new();
    let empty = PrefabLibrary::default();
    let prefabs = world.get_resource::<PrefabLibrary>().unwrap_or(&empty);
    for path in paths {
        if path.contains(['\\', ':', '\0']) {
            return Err(AssetPreloadError::InvalidPath(path));
        }
        if path.starts_with("prefabs/") {
            if !ProjectPath::new(&path).is_ok_and(|normalized| normalized.as_str() == path) {
                return Err(AssetPreloadError::InvalidPath(path));
            }
            assets.extend(prefabs.get(&path)?.asset_paths());
        } else {
            let asset = AssetPath::new(&path)?;
            asset.kind()?;
            if asset.label().is_some() || asset.file().as_str() != path {
                return Err(AssetPreloadError::InvalidPath(path));
            }
            assets.insert(asset);
        }
    }
    world.resource_or_default::<AssetServer>().hold(assets);
    sync_loading_pause(world);
    Ok(())
}
