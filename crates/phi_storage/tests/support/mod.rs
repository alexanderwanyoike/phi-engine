//! A store in a temporary folder, for the tests of the save files.

use std::path::{Path, PathBuf};

use phi_storage::{SaveData, SlotId, Storage, StorageTarget};

pub const GAME: &str = "Neon Survivors";

/// The store of a game that starts with this user folder.
pub fn open(folder: &Path, game: &str) -> Storage {
    let data = folder.to_path_buf();
    Storage::open(StorageTarget::Folders { data }, game)
}

pub fn slot(file: &str, slot: &str) -> SlotId {
    SlotId {
        file: file.parse().expect("the name of the save"),
        slot: slot.parse().expect("the name of the slot"),
    }
}

pub fn data(version: u32, json: &str) -> SaveData {
    SaveData {
        version: version.try_into().expect("a version of 1 or more"),
        data: serde_json::from_str(json).expect("the data of the game"),
    }
}

/// The file of the slot `progress/main` in this user folder.
pub fn main_file(folder: &Path) -> PathBuf {
    folder
        .join("phi")
        .join("games")
        .join(GAME)
        .join("saves/progress/main.json")
}
