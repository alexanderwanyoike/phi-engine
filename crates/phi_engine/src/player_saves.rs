use std::path::{Path, PathBuf};

use etcetera::base_strategy::BaseStrategy;
use phi_core::World;
use phi_storage::{Storage, StorageTarget};

/// Puts the save files of the player in the world, in place of the saves in memory that each
/// app starts with.
pub(crate) fn open_player_saves(world: &mut World, game_name: &str) {
    let folders = etcetera::base_strategy::choose_native_strategy().ok();
    let target = storage_target(folders.map(|user| (user.config_dir(), user.data_dir())));
    world.insert_resource(Storage::open(target, game_name));
}

/// Puts the save files of this folder in the world, which is not the folder of the player.
pub(crate) fn open_saves_in(world: &mut World, folder: &Path, game_name: &str) {
    let path = folder.to_owned();
    world.insert_resource(Storage::open(StorageTarget::GameFolder { path }, game_name));
}

/// The target for the configuration folder and the data folder of the user.
fn storage_target(folders: Option<(PathBuf, PathBuf)>) -> StorageTarget {
    folders.map_or(StorageTarget::NoUserFolder, |(config, data)| {
        StorageTarget::Folders { config, data }
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use phi_storage::StorageTarget;

    use super::storage_target;

    #[test]
    fn a_user_with_no_home_folder_has_a_store_that_tells_it() {
        assert!(matches!(storage_target(None), StorageTarget::NoUserFolder));
        let [config, data] = ["/home/pip/config", "/home/pip/data"].map(PathBuf::from);
        let target = storage_target(Some((config.clone(), data.clone())));
        assert_eq!(target, StorageTarget::Folders { config, data });
    }
}
