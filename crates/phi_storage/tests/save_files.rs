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

/// Saves data that the store must refuse over a good save, and gives the error text. The old
/// save must stay.
fn refusal(id: &SlotId, refused: SaveData) -> String {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    storage
        .write(id.clone(), data(2, r#"{"level":4}"#))
        .unwrap();

    let error = storage
        .write(id.clone(), refused)
        .expect_err("the store accepted the data");

    for storage in [storage, open(folder.path(), GAME)] {
        assert_eq!(saved(&storage, id), Some((2, r#"{"level":4}"#.to_owned())));
    }
    error.to_string()
}

#[test]
fn data_that_phi_cannot_read_again_is_an_error_and_the_old_save_stays() {
    let main = slot("progress", "main");
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (json, reason) in [
        (
            r#"{"list":[{"level":5,"level":6}]}"#,
            "data.list[0].level: the object has the key \"level\" two times",
        ),
        (r#"{"name":"\ud83d"}"#, "unexpected end of hex escape"),
        (r#"{"\ud83d":1}"#, "unexpected end of hex escape"),
        (deep.as_str(), "recursion limit exceeded"),
        ("1e400", "number out of range"),
    ] {
        let error = refusal(&main, data(2, json));
        assert!(
            error.starts_with("cannot save saves/progress/main.json: "),
            "{error}"
        );
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn a_slot_has_at_most_1_mebibyte_of_json() {
    let main = slot("progress", "main");
    let of_size = |size: usize| data(2, &format!("\"{}\"", "a".repeat(size - 2)));
    let folder = tempfile::tempdir().unwrap();

    open(folder.path(), GAME)
        .write(main.clone(), of_size(1_048_576))
        .unwrap();
    let storage = open(folder.path(), GAME);
    let (_, text) = saved(&storage, &main).expect("the largest save");
    assert_eq!(text.len(), 1_048_576);

    assert_eq!(
        refusal(&main, of_size(1_048_577)),
        "cannot save saves/progress/main.json: the data has 1048577 bytes, and a slot has at \
         most 1048576"
    );
}

#[test]
fn each_accepted_value_has_the_same_text_after_a_new_start() {
    let folder = tempfile::tempdir().unwrap();
    let main = slot("progress", "main");
    let deep = format!("{}{}", "[".repeat(100), "]".repeat(100));
    for json in [
        "0.1",
        "9007199254740993",
        "-0",
        "null",
        "{}",
        r#""\ud83d\udc7e""#,
        "\"\u{1f47e}\"",
        "{ \"b\": 1,\n\t\"a\": [ 2 ] }",
        &deep,
    ] {
        open(folder.path(), GAME)
            .write(main.clone(), data(1, json))
            .unwrap();
        let storage = open(folder.path(), GAME);
        assert_eq!(saved(&storage, &main), Some((1, json.to_owned())));
    }
}
