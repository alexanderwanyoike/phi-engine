//! A small file of the engine next to the settings file.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;

use phi_storage::{Storage, StorageTarget};

const NAME: &str = "start.toml";

#[test]
fn a_side_file_is_next_to_the_settings_file() {
    let user = tempfile::tempdir().unwrap();
    let (config, data) = (user.path().join("config"), user.path().join("data"));
    let game_folder = user.path().join("game");
    let targets = [
        (
            StorageTarget::Folders {
                config: config.clone(),
                data,
            },
            config.join("phi/games/Tempo"),
        ),
        (
            StorageTarget::GameFolder {
                path: game_folder.clone(),
            },
            game_folder,
        ),
    ];
    for (target, folder) in targets {
        let file = Storage::open(target, "Tempo").side_file(NAME).unwrap();
        assert_eq!(file.read().unwrap(), None);

        file.write("mode = 1").unwrap();
        file.write("mode = 2").unwrap();

        assert_eq!(fs::read_to_string(folder.join(NAME)).unwrap(), "mode = 2");
        assert_eq!(file.read().unwrap().as_deref(), Some("mode = 2"));
        file.remove().unwrap();
        file.remove().unwrap();
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }
}

#[test]
fn a_store_with_no_files_has_no_side_file() {
    for target in [StorageTarget::Memory, StorageTarget::NoUserFolder] {
        assert!(Storage::open(target, "Tempo").side_file(NAME).is_none());
    }
}

#[test]
fn a_side_file_in_a_folder_that_cannot_be_there_gives_an_error() {
    let user = tempfile::tempdir().unwrap();
    let path = user.path().join("a file");
    fs::write(&path, "").unwrap();
    let store = Storage::open(StorageTarget::GameFolder { path }, "Tempo");

    assert!(store.side_file(NAME).unwrap().write("mode = 1").is_err());
}
