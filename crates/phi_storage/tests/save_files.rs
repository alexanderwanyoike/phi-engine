//! The save slots of a game in files. Each test has a temporary folder of its own, so no test
//! reads or changes the real saves of the user.

use std::fs;
use std::path::{Path, PathBuf};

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

/// The file of the slot `progress/main` in this user folder.
fn main_file(folder: &Path) -> PathBuf {
    folder
        .join("phi")
        .join("games")
        .join(GAME)
        .join("saves/progress/main.json")
}

/// The error of a save over a file with this text. The file must stay.
fn refusal_over(text: &str) -> String {
    let folder = tempfile::tempdir().unwrap();
    let file = main_file(folder.path());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, text).unwrap();

    let error = open(folder.path(), GAME)
        .write(slot("progress", "main"), data(2, "{}"))
        .expect_err("the store wrote over the file");

    assert_eq!(fs::read_to_string(&file).unwrap(), text);
    error.to_string()
}

#[test]
fn a_save_does_not_replace_a_file_that_phi_cannot_use() {
    for damaged in [
        "",
        "not JSON",
        r#"{ "version": 1, "data": {} }"#,
        r#"{ "phi_save": 0, "version": 1, "data": {} }"#,
        r#"{ "phi_save": 1, "version": 0, "data": {} }"#,
        r#"{ "phi_save": 1, "version": 1 }"#,
        r#"{ "phi_save": 1, "version": 1, "data": { "a": 1, "a": 2 } }"#,
    ] {
        assert_eq!(
            refusal_over(damaged),
            "cannot save saves/progress/main.json: the file there is damaged. Delete the slot \
             first",
            "{damaged}"
        );
    }

    // Phi does not look at the other fields of a newer form.
    for newer in [
        r#"{ "phi_save": 2, "version": 1, "data": {} }"#,
        r#"{ "phi_save": 5000000000, "version": "x", "a": 1, "a": 2 }"#,
    ] {
        assert_eq!(
            refusal_over(newer),
            "cannot save saves/progress/main.json: a newer version of Phi wrote the file there. \
             Delete the slot first",
            "{newer}"
        );
    }
}

#[test]
fn a_file_over_the_size_limit_is_not_read_as_damaged_data() {
    let large = format!(
        r#"{{ "phi_save": 1, "version": 1, "data": "{}" }}"#,
        "a".repeat(1_100_000)
    );
    assert_eq!(
        refusal_over(&large),
        "cannot save saves/progress/main.json: Phi cannot read the file there (file too large). \
         Start a newer version of the game. If it also cannot read the file, delete the slot"
    );
}

#[test]
fn a_file_that_the_system_does_not_let_phi_read_is_not_damaged_data() {
    let folder = tempfile::tempdir().unwrap();
    // The read of a folder fails on each system, also for a user with all permissions.
    fs::create_dir_all(main_file(folder.path())).unwrap();

    let error = open(folder.path(), GAME)
        .write(slot("progress", "main"), data(2, "{}"))
        .expect_err("the store wrote over the file")
        .to_string();

    assert!(
        error.starts_with("cannot save saves/progress/main.json: Phi cannot read the file there ("),
        "{error}"
    );
    // The file can be good, so the text must not tell the user to delete it.
    assert!(
        error.ends_with(
            "). Close other programs that use the file or correct its permissions, then start \
             the game again"
        ),
        "{error}"
    );
}

#[test]
fn a_save_with_a_lower_version_than_the_slot_is_an_error() {
    assert_eq!(
        refusal(&slot("progress", "main"), data(1, "{}")),
        "cannot save saves/progress/main.json with version 1: the slot has data of version 2. \
         Delete the slot first"
    );
}

#[test]
fn two_names_that_differ_only_in_case_are_an_error() {
    // Windows and macOS would use one file for the two names.
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    storage
        .write(slot("progress", "pip"), data(1, "{}"))
        .unwrap();

    for (id, name, existing) in [
        (slot("progress", "Pip"), "Pip", "pip"),
        (slot("Progress", "pip"), "Progress", "progress"),
        (slot("PROGRESS", "main"), "PROGRESS", "progress"),
    ] {
        for result in [storage.delete(&id), storage.write(id, data(1, "{}"))] {
            assert_eq!(
                result.expect_err("the store accepted the name").to_string(),
                format!(
                    "the save name '{name}' differs from '{existing}' only in upper and lower \
                     case. Use '{existing}' or a different name"
                )
            );
        }
    }

    // The slots of two saves can have names that differ only in case.
    storage.write(slot("score", "PIP"), data(1, "{}")).unwrap();
}

#[test]
fn a_save_folder_with_no_slots_keeps_its_name() {
    // The folder stays on the disk, so Windows and macOS would write a different case into it.
    let folder = tempfile::tempdir().unwrap();
    let pip = slot("progress", "pip");
    let mut storage = open(folder.path(), GAME);
    storage.write(pip.clone(), data(1, "{}")).unwrap();
    storage.delete(&pip).unwrap();

    for mut storage in [storage, open(folder.path(), GAME)] {
        let error = storage
            .write(slot("Progress", "pip"), data(1, "{}"))
            .expect_err("the store accepted the name");
        assert!(error.to_string().contains("Use 'progress'"), "{error}");
        storage.write(pip.clone(), data(1, "{}")).unwrap();
        storage.delete(&pip).unwrap();
    }
}

// Only the usual file systems of Linux can have the two names.
#[cfg(target_os = "linux")]
#[test]
fn files_with_names_that_differ_only_in_case_each_stay_a_slot() {
    let ids = [
        slot("progress", "Pip"),
        slot("progress", "pip"),
        slot("Progress", "pip"),
    ];
    let folder = tempfile::tempdir().unwrap();
    // A person can copy such files into the folder.
    let saves = main_file(folder.path())
        .ancestors()
        .nth(2)
        .unwrap()
        .to_owned();
    for id in &ids {
        let file = saves.join(format!("{}/{}.json", id.file, id.slot));
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, r#"{ "phi_save": 1, "version": 1, "data": 0 }"#).unwrap();
    }

    let mut storage = open(folder.path(), GAME);
    for (number, id) in ids.iter().enumerate() {
        let json = number.to_string();
        storage.write(id.clone(), data(1, &json)).unwrap();
    }
    let mut storage = open(folder.path(), GAME);
    for (number, id) in ids.iter().enumerate() {
        assert_eq!(saved(&storage, id), Some((1, number.to_string())));
        storage.delete(id).unwrap();
        assert_eq!(open(folder.path(), GAME).slots().count(), 2 - number);
    }
}

#[test]
fn two_games_with_the_same_slot_names_do_not_share_data() {
    let folder = tempfile::tempdir().unwrap();
    let main = slot("progress", "main");
    for (game, json) in [(GAME, "1"), ("Lampwarden", "2")] {
        open(folder.path(), game)
            .write(main.clone(), data(1, json))
            .unwrap();
    }

    for (game, json) in [(GAME, "1"), ("Lampwarden", "2")] {
        let storage = open(folder.path(), game);
        assert_eq!(saved(&storage, &main), Some((1, json.to_owned())));
    }
}

#[cfg(unix)]
#[test]
fn the_error_of_a_write_gives_no_folder_of_the_user() {
    use std::os::unix::fs::PermissionsExt;

    let folder = tempfile::tempdir().unwrap();
    let saves = main_file(folder.path()).parent().unwrap().to_owned();
    fs::create_dir_all(&saves).unwrap();
    fs::set_permissions(&saves, fs::Permissions::from_mode(0o555)).unwrap();

    let error = open(folder.path(), GAME)
        .write(slot("progress", "main"), data(1, "{}"))
        .expect_err("the store wrote the file");

    assert_eq!(
        error.to_string(),
        "cannot write saves/progress/main.json: permission denied"
    );
}

#[test]
fn a_delete_removes_the_save_and_makes_the_slot_free() {
    let main = slot("progress", "main");
    for text in [
        r#"{ "phi_save": 1, "version": 3, "data": {} }"#,
        r#"{ "phi_save": 2 }"#,
        "not JSON",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let file = main_file(folder.path());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, text).unwrap();
        let mut storage = open(folder.path(), GAME);

        storage.delete(&main).unwrap();
        assert_eq!(storage.slots().count(), 0);
        assert!(!file.exists(), "{text}");

        storage.write(main.clone(), data(1, "{}")).unwrap();
    }
}

#[test]
fn a_delete_that_fails_keeps_the_slot() {
    let folder = tempfile::tempdir().unwrap();
    // The system does not delete a folder as a file.
    fs::create_dir_all(main_file(folder.path())).unwrap();
    let mut storage = open(folder.path(), GAME);

    let error = storage
        .delete(&slot("progress", "main"))
        .expect_err("the store deleted the folder");

    assert!(
        error
            .to_string()
            .starts_with("cannot delete saves/progress/main.json: "),
        "{error}"
    );
    assert_eq!(storage.slots().count(), 1);
}

#[test]
fn a_store_in_memory_has_the_same_rules_and_ends_with_the_store() {
    let main = slot("progress", "main");
    let mut storage = Storage::open(StorageTarget::default(), GAME);

    storage.write(main.clone(), data(2, "[1]")).unwrap();
    assert_eq!(saved(&storage, &main), Some((2, "[1]".to_owned())));
    assert!(storage.write(main.clone(), data(1, "[]")).is_err());
    assert!(storage.write(main.clone(), data(2, "1e400")).is_err());
    storage.delete(&main).unwrap();
    // A slot with no data is not an error.
    storage.delete(&main).unwrap();
    assert_eq!(storage.slots().count(), 0);

    storage.write(main.clone(), data(1, "[]")).unwrap();
    let storage = Storage::open(StorageTarget::default(), GAME);
    assert_eq!(storage.slots().count(), 0);
}
