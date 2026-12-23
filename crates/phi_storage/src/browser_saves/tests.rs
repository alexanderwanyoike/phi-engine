//! The rules of the saves in a page, with a storage that is only in memory. `tests/web` checks
//! them in Chrome.

use std::num::NonZeroU32;

use serde_json::value::RawValue;

use crate::browser_saves::BrowserSaves;
use crate::fake_page::FakePage;
use crate::loaded_save::LoadedSave;
use crate::save_data::SaveData;
use crate::slot_id::SlotId;
use crate::storage::Storage;
use crate::storage_error::StorageError;
use crate::unseen_saves::UnseenSaves;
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
    Storage::with_saves(BrowserSaves::open(Box::new(page.clone()), game))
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

const BAD_KEY: &str = "phi/Game A/saves/progress/main.bad";
const SECOND_BAD_KEY: &str = "phi/Game A/saves/progress/main.bad-2";
const NEWER_FORM: &str = r#"{ "phi_save": 2, "anything": [] }"#;
const NEWER_VERSION: &str = r#"{ "phi_save": 1, "version": 2, "data": [] }"#;

fn failed(reason: &str) -> WriteState {
    WriteState::Failed {
        reason: reason.to_owned(),
    }
}

#[test]
fn a_full_storage_keeps_the_old_save() {
    let page = FakePage::new();
    let mut storage = open(&page, GAME);
    save(&mut storage, "[1]");
    let old_values = page.values();
    page.set_free_bytes(2);

    let state = save(&mut storage, "[1, 2, 3]");

    let no_space = failed("cannot write saves/progress/main: no storage space");
    assert_eq!(state, no_space);
    // The game goes on with the new data, and the next start has the old data.
    assert_eq!(load(&storage), "[1, 2, 3]");
    assert_eq!(page.values(), old_values);
    assert_eq!(load(&open(&page, GAME)), "[1]");
}

#[test]
fn each_damaged_save_gets_a_free_key() {
    let page = FakePage::new();
    for (damaged, copy) in [("{ half", BAD_KEY), ("", SECOND_BAD_KEY)] {
        page.put(MAIN_KEY, damaged);
        let mut storage = open(&page, GAME);
        assert_eq!(load(&storage), "Recovered");
        assert_eq!(page.values()[MAIN_KEY], damaged);

        assert_eq!(save(&mut storage, "[1]"), WriteState::Saved);
        assert_eq!(page.values()[copy], damaged);
        assert_eq!(load(&open(&page, GAME)), "[1]");
    }
    assert_eq!(page.values()[BAD_KEY], "{ half");
    // A copy is not a slot.
    assert_eq!(open(&page, GAME).slots().count(), 1);
}

#[test]
fn a_damaged_save_with_no_space_for_its_copy_stays_in_its_key() {
    let page = FakePage::new();
    page.put(MAIN_KEY, &"x".repeat(1000));
    let old_values = page.values();
    let mut storage = open(&page, GAME);
    page.set_free_bytes(1000);

    let no_space = "cannot save saves/progress/main: Phi cannot copy the old save there \
                    (no storage space)";
    assert_eq!(save(&mut storage, "[1]"), failed(no_space));
    assert_eq!(page.values(), old_values);

    page.set_free_bytes(5000);
    assert_eq!(save(&mut storage, "[2]"), WriteState::Saved);
    assert_eq!(page.values()[BAD_KEY], old_values[MAIN_KEY]);
}

#[test]
fn a_failed_save_leaves_no_copy_of_the_damaged_save() {
    let page = FakePage::new();
    page.put(MAIN_KEY, "{ half");
    let old_values = page.values();
    let mut storage = open(&page, GAME);
    // The copy has enough space, but the save does not.
    page.set_free_bytes(100);

    let state = save(&mut storage, &format!("[{}]", "1,".repeat(200) + "1"));

    assert!(matches!(state, WriteState::Failed { .. }), "{state:?}");
    assert_eq!(page.values(), old_values);
}

#[test]
fn a_save_from_a_newer_phi_stays_until_a_delete() {
    let page = FakePage::new();
    page.put(MAIN_KEY, NEWER_FORM);
    let mut storage = open(&page, GAME);
    assert_eq!(load(&storage), "Newer");

    let error = storage.write(main_slot(), save_data(1, "[1]"));
    let newer = "cannot save saves/progress/main: a newer version of Phi wrote this save. Delete \
                 the slot first";
    assert_eq!(error.unwrap_err().to_string(), newer);
    assert_eq!(page.values()[MAIN_KEY], NEWER_FORM);

    storage.delete(&main_slot()).unwrap();
    assert_eq!(save(&mut storage, "[1]"), WriteState::Saved);
}

#[test]
fn a_newer_save_of_a_different_tab_stays() {
    for newer in [NEWER_FORM, NEWER_VERSION] {
        let page = FakePage::new();
        let mut storage = open(&page, GAME);
        save(&mut storage, "[1]");
        page.put(MAIN_KEY, newer);

        assert_eq!(save(&mut storage, "[2]"), WriteState::Newer);

        assert_eq!(page.values()[MAIN_KEY], newer);
    }
}

#[test]
fn the_last_save_of_two_tabs_stays() {
    let page = FakePage::new();
    save(&mut open(&page, GAME), "[0]");
    let mut first = open(&page, GAME);
    let mut second = open(&page, GAME);

    assert_eq!(save(&mut first, "[1]"), WriteState::Saved);
    assert_eq!(save(&mut second, "[2]"), WriteState::Saved);
    assert_eq!(save(&mut first, "[3]"), WriteState::Saved);

    assert_eq!(load(&open(&page, GAME)), "[3]");
}

#[test]
fn a_save_that_the_store_never_read_stays() {
    let page = FakePage::new();
    let mut first = open(&page, GAME);
    let mut second = open(&page, GAME);
    save(&mut second, "[2]");

    let unknown = "cannot save saves/progress/main: a save is there that this game did not \
                   read at its start. Start the game again to use it";
    assert_eq!(save(&mut first, "[1]"), failed(unknown));
    let error = first.delete(&main_slot()).unwrap_err();
    assert_eq!(
        error.to_string(),
        unknown.replace("save saves", "delete saves")
    );

    assert_eq!(load(&open(&page, GAME)), "[2]");
}

const TOO_LARGE: &str = "cannot save saves/progress/main: the save there is too large for this \
                         version of the game. Start a newer version of the game";

#[test]
fn a_save_that_is_too_large_stays() {
    let page = FakePage::new();
    page.put(MAIN_KEY, &" ".repeat(SaveData::MAX_BYTES + 5000));
    let old_values = page.values();
    let mut storage = open(&page, GAME);

    assert_eq!(load(&storage), "Failed { reason: FileTooLarge }");
    let refusal = storage.refusal(&main_slot()).unwrap();
    assert_eq!(refusal.to_string(), TOO_LARGE);
    let error = storage.write(main_slot(), save_data(1, "[1]")).unwrap_err();
    assert_eq!(error.to_string(), TOO_LARGE);
    assert_eq!(page.values(), old_values);
}

#[test]
fn a_save_of_a_different_tab_that_is_too_large_stays() {
    let page = FakePage::new();
    let mut storage = open(&page, GAME);
    save(&mut storage, "[1]");
    page.put(MAIN_KEY, &" ".repeat(SaveData::MAX_BYTES + 5000));
    let old_values = page.values();

    assert_eq!(save(&mut storage, "[2]"), failed(TOO_LARGE));
    assert_eq!(page.values(), old_values);
}

#[test]
fn a_save_that_the_game_cannot_use_gets_a_free_key() {
    let page = FakePage::new();
    save(&mut open(&page, GAME), "[1]");
    let old_save = page.values()[MAIN_KEY].clone();
    let mut storage = open(&page, GAME);

    storage.mark_damaged(&main_slot());
    assert_eq!(load(&storage), "Recovered");
    assert_eq!(page.values()[MAIN_KEY], old_save);

    assert_eq!(save(&mut storage, "[2]"), WriteState::Saved);
    assert_eq!(page.values()[BAD_KEY], old_save);
    // The mark was only for the old save.
    assert_eq!(save(&mut storage, "[3]"), WriteState::Saved);
    assert_eq!(page.values().len(), 2);
}

/// The full storage refuses the save `[1, 2, 3]`, so the key keeps the good save `[1]`. Then the
/// game cannot use the new data.
fn mark_after_a_failed_save(page: &FakePage) -> Storage {
    let mut storage = open(page, GAME);
    save(&mut storage, "[1]");
    page.set_free_bytes(2);
    let state = save(&mut storage, "[1, 2, 3]");
    assert!(matches!(state, WriteState::Failed { .. }), "{state:?}");
    storage.mark_damaged(&main_slot());
    assert_eq!(load(&storage), "Recovered");
    page.set_free_bytes(5000);
    storage
}

#[test]
fn a_good_save_stays_after_a_failed_save_that_the_game_cannot_use() {
    for marks in [1, 2] {
        let page = FakePage::new();
        let mut storage = mark_after_a_failed_save(&page);
        let good_save = page.values()[MAIN_KEY].clone();
        for _ in 1..marks {
            storage.mark_damaged(&main_slot());
        }

        assert_eq!(save(&mut storage, "[3]"), WriteState::Saved);

        assert_eq!(page.values().get(BAD_KEY), Some(&good_save));
        assert_eq!(load(&open(&page, GAME)), "[3]");
        // The mark was only for the failed save.
        assert_eq!(save(&mut storage, "[4]"), WriteState::Saved);
        assert_eq!(page.values().len(), 2);
    }
}

#[test]
fn a_delete_after_a_failed_save_that_the_game_cannot_use_leaves_nothing() {
    let page = FakePage::new();
    let mut storage = mark_after_a_failed_save(&page);

    storage.delete(&main_slot()).unwrap();

    assert_eq!(load(&storage), "New");
    assert!(page.values().is_empty());
    assert_eq!(save(&mut storage, "[3]"), WriteState::Saved);
    assert_eq!(page.values().len(), 1);
}

const BLOCKED: &str = "saves/progress/main: the browser blocks the storage of \
                       this page (permission denied). Permit site data for this page in the \
                       browser, then load the page again";

#[test]
fn a_blocked_storage_keeps_the_save_only_in_memory() {
    let page = FakePage::new();
    page.block();
    let mut storage = open(&page, GAME);
    // The game must not take the player as new.
    assert_eq!(load(&storage), "Failed { reason: PermissionDenied }");
    let unseen = UnseenSaves {
        file: None,
        reason: BLOCKED.split_once(": ").unwrap().1.to_owned(),
        takes_saves: true,
    };
    assert_eq!(storage.unseen(), [unseen]);

    for json in ["[1]", "[2]"] {
        assert_eq!(
            save(&mut storage, json),
            failed(&format!("cannot save {BLOCKED}"))
        );
        assert_eq!(load(&storage), json);
    }

    let error = storage.delete(&main_slot()).unwrap_err();
    assert_eq!(error.to_string(), format!("cannot change {BLOCKED}"));
    assert_eq!(load(&storage), "[2]");
    assert!(page.values().is_empty());
}

#[test]
fn a_storage_that_the_browser_blocks_later_keeps_the_old_save() {
    let page = FakePage::new();
    let mut storage = open(&page, GAME);
    save(&mut storage, "[1]");
    let old_values = page.values();
    page.block();

    assert_eq!(
        save(&mut storage, "[2]"),
        failed(&format!("cannot save {BLOCKED}"))
    );
    let error = storage.delete(&main_slot()).unwrap_err();
    assert_eq!(error.to_string(), format!("cannot change {BLOCKED}"));

    assert_eq!(load(&storage), "[2]");
    assert_eq!(page.values(), old_values);
}

#[test]
fn a_damaged_save_gives_one_warning_also_when_each_save_over_it_fails() {
    let page = FakePage::new();
    page.put(MAIN_KEY, &"x".repeat(1000));

    let log = phi_test_log::log_text(|| {
        let mut storage = open(&page, GAME);
        page.set_free_bytes(1000);
        for json in ["[1]", "[2]"] {
            assert!(matches!(
                save(&mut storage, json),
                WriteState::Failed { .. }
            ));
        }
    });

    let warnings = log
        .lines()
        .filter(|line| line.contains("The save is damaged"));
    assert_eq!(warnings.count(), 1, "{log}");
}
