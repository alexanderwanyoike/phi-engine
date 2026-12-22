//! The save slots of a game in files. Each test has a temporary folder of its own, so no test
//! reads or changes the real saves of the user.

use std::path::Path;

use phi_storage::{SaveData, SlotId, Storage, StorageTarget, StoredCopy};

const GAME: &str = "Neon Survivors";

/// The store of a game that starts with this user folder.
fn open(folder: &Path, game: &str) -> Storage {
    let data = folder.to_path_buf();
    Storage::open(StorageTarget::Folders { data }, game)
}

fn slot(file: &str, slot: &str) -> SlotId {
    SlotId {
        file: file.parse().expect("the name of the save"),
        slot: slot.parse().expect("the name of the slot"),
    }
}

fn data(version: u32, json: &str) -> SaveData {
    SaveData {
        version: version.try_into().expect("a version of 1 or more"),
        data: serde_json::from_str(json).expect("the data of the game"),
    }
}

/// The version and the JSON text of a slot, if its main copy is good.
fn saved(storage: &Storage, id: &SlotId) -> Option<(u32, String)> {
    let (_, slot) = storage.slots().find(|(slot_id, _)| *slot_id == id)?;
    match &slot.main {
        StoredCopy::Good(save) => Some((save.version.get(), save.data.get().to_owned())),
        _ => None,
    }
}

#[test]
fn a_save_loads_again_from_a_new_store_on_the_same_folder() {
    let folder = tempfile::tempdir().unwrap();
    let main = slot("progress", "main");
    let json = r#"{ "highestLevel": 4, "bestSeconds": [81.2, 95.0] }"#;

    open(folder.path(), GAME)
        .write(main.clone(), data(2, json))
        .unwrap();

    let storage = open(folder.path(), GAME);
    assert_eq!(saved(&storage, &main), Some((2, json.to_owned())));
}
