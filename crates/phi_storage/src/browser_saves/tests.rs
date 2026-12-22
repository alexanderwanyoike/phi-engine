//! The rules of the saves in a page, with a storage that is only in memory. `tests/web` checks
//! them in Chrome.

use std::num::NonZeroU32;

use serde_json::value::RawValue;

use crate::fake_page::FakePage;
use crate::loaded_save::LoadedSave;
use crate::save_data::SaveData;
use crate::slot_id::SlotId;
use crate::storage::Storage;
use crate::storage_error::StorageError;
use crate::write_state::WriteState;

const GAME: &str = "Game A";
const MAIN_KEY: &str = "phi/Game A/saves/progress/main";

fn slot_id(file: &str, slot: &str) -> SlotId {
    SlotId {
        file: file.parse().unwrap(),
        slot: slot.parse().unwrap(),
    }
}

fn main_slot() -> SlotId {
    slot_id("progress", "main")
}

fn save_data(version: u32, json: &str) -> SaveData {
    SaveData {
        version: NonZeroU32::new(version).unwrap(),
        data: RawValue::from_string(json.to_owned()).unwrap(),
    }
}

fn open(page: &FakePage, game: &str) -> Storage {
    Storage::open_browser(Box::new(page.clone()), game)
}

/// The state of the main slot after this save.
fn save(storage: &mut Storage, json: &str) -> WriteState {
    storage.write(main_slot(), save_data(1, json)).unwrap();
    let mut slots = storage.slots();
    let state = slots.find_map(|(id, slot)| (*id == main_slot()).then_some(&slot.write));
    state.unwrap().clone()
}

/// The JSON text that the game gets from the main slot, or the state with no data.
fn load(storage: &Storage) -> String {
    match storage.load(&main_slot()).unwrap() {
        LoadedSave::Good(save) => save.data.get().to_owned(),
        state => format!("{state:?}"),
    }
}

#[test]
fn a_save_is_there_at_the_next_start() {
    let page = FakePage::new();
    let mut storage = open(&page, GAME);
    assert_eq!(load(&storage), "New");

    assert_eq!(save(&mut storage, "[1]"), WriteState::Saved);
    assert_eq!(save(&mut storage, "[2]"), WriteState::Saved);

    assert_eq!(load(&open(&page, GAME)), "[2]");
    let keys: Vec<_> = page.values().into_keys().collect();
    assert_eq!(keys, [MAIN_KEY]);
}

#[test]
fn a_deleted_save_is_new_at_the_next_start() {
    let page = FakePage::new();
    let mut storage = open(&page, GAME);
    save(&mut storage, "[1]");

    storage.delete(&main_slot()).unwrap();

    assert_eq!(load(&storage), "New");
    assert_eq!(load(&open(&page, GAME)), "New");
    assert!(page.values().is_empty());
}

#[test]
fn two_games_on_one_origin_do_not_share_a_save() {
    let page = FakePage::new();
    save(&mut open(&page, "Game A"), "[1]");
    save(&mut open(&page, "Game B"), "[2]");

    assert_eq!(load(&open(&page, "Game A")), "[1]");
    assert_eq!(load(&open(&page, "Game B")), "[2]");
    assert_eq!(load(&open(&page, "Game")), "New");
}

#[test]
fn a_name_that_differs_only_in_case_is_an_error_after_a_new_start() {
    let page = FakePage::new();
    save(&mut open(&page, GAME), "[1]");
    let mut storage = open(&page, GAME);

    for id in [slot_id("Progress", "main"), slot_id("progress", "Main")] {
        let error = storage.write(id, save_data(1, "[2]")).unwrap_err();
        assert!(matches!(error, StorageError::NameCase { .. }), "{error}");
    }
}
