//! The names and the data of a save, for the tests of the store.

use phi_storage::{SaveData, SlotId};

pub const GAME: &str = "Neon Survivors";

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
