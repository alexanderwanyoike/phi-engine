//! A crash or a damaged file cannot lose a save. Each test has a temporary folder of its own,
//! so no test reads or changes the real saves of the user.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;
use std::time::{Duration, Instant};

use phi_storage::{LoadedSave, SlotId, Storage, StorageTarget, WriteState};

mod support;
use support::{data, slot, GAME};

#[path = "support/main_file.rs"]
mod main_file;
use main_file::main_file;

#[path = "support/user_folder.rs"]
mod user_folder;
use user_folder::open;

fn main_slot() -> SlotId {
    slot("progress", "main")
}

/// The file `name` next to `main.json`.
fn beside(folder: &Path, name: &str) -> PathBuf {
    main_file(folder).with_file_name(name)
}

/// A user folder with these files in the folder of the save `progress`.
fn folder_with(files: &[(&str, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(main_file(folder.path()).parent().unwrap()).unwrap();
    for (name, text) in files {
        fs::write(beside(folder.path(), name), text).unwrap();
    }
    folder
}

fn save_text(version: u32, json: &str) -> String {
    format!(r#"{{ "phi_save": 1, "version": {version}, "data": {json} }}"#)
}

/// What the game gets from the slot `progress/main`, as a short text.
fn loaded(storage: &Storage) -> String {
    match storage.load(&main_slot()).unwrap() {
        LoadedSave::New => "new".to_owned(),
        LoadedSave::Good(save) => format!("{} {}", save.version, save.data),
        LoadedSave::Recovered => "recovered".to_owned(),
        LoadedSave::Newer => "newer".to_owned(),
        LoadedSave::Failed { reason } => format!("failed: {reason}"),
    }
}

const DAMAGED: &str = r#"{ "phi_save": 1, "versi"#;
const NEWER: &str = r#"{ "phi_save": 2 }"#;

#[test]
fn a_damaged_save_loads_its_backup() {
    let folder = folder_with(&[
        ("main.json", DAMAGED),
        ("main.bak.json", &save_text(2, "[1]")),
    ]);

    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [1]");
}

#[test]
fn a_slot_loads_the_newest_copy_that_the_game_can_use() {
    let [new, old] = ["[2]", "[1]"].map(|json| save_text(2, json));
    for (files, expected) in [
        (
            vec![("main.json", &*new), ("main.bak.json", &*old)],
            "2 [2]",
        ),
        (vec![("main.bak.json", &old)], "2 [1]"),
        (vec![("main.json", DAMAGED)], "recovered"),
        (
            vec![("main.json", DAMAGED), ("main.bak.json", DAMAGED)],
            "recovered",
        ),
        (vec![("main.bak.json", DAMAGED)], "recovered"),
        (vec![("main.json", NEWER), ("main.bak.json", &old)], "newer"),
        (
            vec![("main.json", DAMAGED), ("main.bak.json", NEWER)],
            "newer",
        ),
        (vec![("main.bak.json", NEWER)], "newer"),
        (vec![("main.json", &new), ("main.bak.json", NEWER)], "2 [2]"),
        // A temporary file, a damaged copy and a different file are not a slot.
        (
            vec![(".tmpAbC123", &new), ("main.bad.json", &new), ("a.txt", "")],
            "new",
        ),
    ] {
        let folder = folder_with(&files);
        assert_eq!(loaded(&open(folder.path(), GAME)), expected, "{files:?}");
    }
}

#[test]
fn a_copy_that_phi_cannot_read_stops_the_load() {
    let save = save_text(2, "[1]");
    for (locked, files) in [
        ("main.json", vec![("main.bak.json", &*save)]),
        ("main.bak.json", vec![("main.json", DAMAGED)]),
        ("main.bak.json", vec![]),
    ] {
        let folder = folder_with(&files);
        // The read of a folder fails on each system, also for a user with all permissions.
        fs::create_dir(beside(folder.path(), locked)).unwrap();

        let state = loaded(&open(folder.path(), GAME));
        assert!(state.starts_with("failed: "), "{locked}: {state}");
    }
}

#[test]
fn a_backup_loads_after_the_player_moves_a_file_that_is_too_large() {
    let large = save_text(2, &format!("\"{}\"", "a".repeat(1_100_000)));
    let folder = folder_with(&[
        ("main.json", &large),
        ("main.bak.json", &save_text(2, "[1]")),
    ]);
    assert_eq!(loaded(&open(folder.path(), GAME)), "failed: file too large");

    fs::rename(main_file(folder.path()), folder.path().join("moved.json")).unwrap();

    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [1]");
}

/// The files next to `main.json` with their text. An entry that is a folder has no text.
fn files(folder: &Path) -> BTreeMap<String, String> {
    fs::read_dir(main_file(folder).parent().unwrap())
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let text = fs::read_to_string(entry.path()).unwrap_or_default();
            (entry.file_name().into_string().unwrap(), text)
        })
        .collect()
}

#[test]
fn a_save_does_not_replace_a_backup_that_phi_cannot_use() {
    let [older, newer] = [2, 3].map(|version| save_text(version, "[1]"));
    for present in [
        vec![("main.json", DAMAGED), ("main.bak.json", NEWER)],
        vec![("main.bak.json", NEWER)],
        vec![("main.json", NEWER), ("main.bak.json", &older)],
        vec![("main.json", DAMAGED), ("main.bak.json", &newer)],
        vec![("main.bak.json", &newer)],
    ] {
        let folder = folder_with(&present);
        let before = files(folder.path());

        let result = open(folder.path(), GAME).write(main_slot(), data(2, "[2]"));

        assert!(result.is_err(), "{present:?}");
        assert_eq!(files(folder.path()), before);
    }
}

#[test]
fn a_save_does_not_replace_a_backup_that_the_system_does_not_let_phi_read() {
    for present in [vec![("main.json", DAMAGED)], vec![]] {
        let folder = folder_with(&present);
        fs::create_dir(beside(folder.path(), "main.bak.json")).unwrap();
        let before = files(folder.path());

        let result = open(folder.path(), GAME).write(main_slot(), data(2, "[2]"));

        assert!(result.is_err(), "{present:?}");
        assert_eq!(files(folder.path()), before);
    }
}

/// Saves data of version 2 in the slot `progress/main`.
fn save(storage: &mut Storage, json: &str) {
    storage.write(main_slot(), data(2, json)).unwrap();
    storage.finish();
}

#[test]
fn each_save_makes_the_last_good_save_the_backup() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    for json in ["[1]", "[2]", "[3]"] {
        save(&mut storage, json);
    }

    let names: Vec<String> = files(folder.path()).into_keys().collect();
    assert_eq!(names, ["main.bak.json", "main.json"]);
    fs::write(main_file(folder.path()), DAMAGED).unwrap();
    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [2]");
}

#[test]
fn the_first_save_after_a_damaged_file_keeps_the_file_with_a_free_name() {
    let backup = save_text(2, "[1]");
    let folder = folder_with(&[
        ("main.json", DAMAGED),
        ("main.bak.json", &backup),
        ("main.bad.json", "a file of the player"),
    ]);
    save(&mut open(folder.path(), GAME), "[2]");

    let main = main_file(folder.path());
    fs::write(&main, "damaged again").unwrap();
    save(&mut open(folder.path(), GAME), "[3]");

    let files = files(folder.path());
    assert_eq!(files["main.bad.json"], "a file of the player");
    assert_eq!(files["main.bad-2.json"], DAMAGED);
    assert_eq!(files["main.bad-3.json"], "damaged again");
    assert_eq!(files["main.bak.json"], backup);
    assert_eq!(files.len(), 5);
    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [3]");
}

#[test]
fn the_store_keeps_each_form_of_a_damaged_file() {
    for damaged in [
        "",
        "not JSON",
        r#"{ "version": 1, "data": {} }"#,
        r#"{ "phi_save": 0, "version": 1, "data": {} }"#,
        r#"{ "phi_save": 1, "version": 0, "data": {} }"#,
        r#"{ "phi_save": 1, "version": 1 }"#,
        r#"{ "phi_save": 1, "version": 1, "data": { "a": 1, "a": 2 } }"#,
    ] {
        let folder = folder_with(&[("main.json", damaged)]);
        save(&mut open(folder.path(), GAME), "[1]");

        let files = files(folder.path());
        assert_eq!(files["main.bad.json"], damaged);
        assert_eq!(files.len(), 2, "{damaged}");
        assert_eq!(loaded(&open(folder.path(), GAME)), "2 [1]");
    }
}

#[test]
fn a_delete_removes_the_backup_first() {
    let folder = folder_with(&[("main.bak.json", &save_text(2, "[1]"))]);
    // The system does not delete a folder as a file, so the delete stops at the main file.
    fs::create_dir(main_file(folder.path())).unwrap();

    let result = open(folder.path(), GAME).delete(&main_slot());

    assert!(result.is_err());
    let names: Vec<String> = files(folder.path()).into_keys().collect();
    assert_eq!(names, ["main.json"]);
}

#[test]
fn a_file_that_becomes_newer_or_locked_while_the_store_is_open_stays() {
    let newer_version = save_text(3, "[9]");
    for text in [NEWER, &newer_version] {
        let folder = tempfile::tempdir().unwrap();
        let mut storage = open(folder.path(), GAME);
        save(&mut storage, "[1]");
        fs::write(main_file(folder.path()), text).unwrap();
        let before = files(folder.path());

        save(&mut storage, "[2]");

        assert_eq!(write_state(&storage), WriteState::Newer);
        assert_eq!(files(folder.path()), before);
    }

    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    fs::create_dir_all(main_file(folder.path())).unwrap();

    save(&mut storage, "[2]");

    let WriteState::Failed { reason } = write_state(&storage) else {
        panic!("the store wrote over a file that it cannot read");
    };
    assert!(
        reason.starts_with("cannot save saves/progress/main: Phi cannot read the save there"),
        "{reason}"
    );
    assert_eq!(files(folder.path()).len(), 1);
}

fn write_state(storage: &Storage) -> WriteState {
    let main = main_slot();
    let (_, slot) = storage.slots().find(|(id, _)| **id == main).unwrap();
    slot.write.clone()
}

#[cfg(unix)]
#[test]
fn a_save_in_a_read_only_folder_fails_and_the_new_data_stays_in_memory() {
    use std::os::unix::fs::PermissionsExt;

    let old = save_text(2, "[1]");
    let folder = folder_with(&[("main.json", &old)]);
    let saves = beside(folder.path(), "");
    let set_mode = |mode| fs::set_permissions(&saves, fs::Permissions::from_mode(mode)).unwrap();
    let mut storage = open(folder.path(), GAME);

    set_mode(0o555);
    save(&mut storage, "[2]");
    set_mode(0o755);

    let reason = "cannot write saves/progress/main: permission denied".to_owned();
    assert_eq!(write_state(&storage), WriteState::Failed { reason });
    assert_eq!(loaded(&storage), "2 [2]");
    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [1]");

    // The game can save again.
    save(&mut storage, "[3]");
    assert_eq!(write_state(&storage), WriteState::Saved);
}

#[test]
fn a_store_shows_the_state_of_a_save_and_keeps_only_the_newest_of_many() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    for number in 0..100 {
        let json = format!("[{number}]");
        storage.write(main_slot(), data(2, &json)).unwrap();
        assert_eq!(write_state(&storage), WriteState::Saving);
        assert_eq!(loaded(&storage), format!("2 {json}"));
    }
    storage
        .write(slot("score", "main"), data(1, "[7]"))
        .unwrap();

    storage.finish();

    assert_eq!(write_state(&storage), WriteState::Saved);
    let storage = open(folder.path(), GAME);
    assert_eq!(loaded(&storage), "2 [99]");
    assert_eq!(storage.slots().count(), 2);
}

#[test]
fn poll_gives_the_result_of_a_save_with_no_wait() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    storage.write(main_slot(), data(2, "[1]")).unwrap();

    let start = Instant::now();
    while write_state(&storage) == WriteState::Saving {
        assert!(start.elapsed() < Duration::from_secs(60), "no result");
        storage.poll();
        std::thread::yield_now();
    }

    assert_eq!(write_state(&storage), WriteState::Saved);
}

#[test]
fn a_file_that_the_store_never_read_stays() {
    // For example, a different copy of the game made it, or its drive was not connected.
    let other = save_text(2, "[9]");
    for file in ["main.json", "main.bak.json"] {
        for text in [&*other, DAMAGED] {
            let folder = folder_with(&[]);
            let mut storage = open(folder.path(), GAME);
            fs::write(beside(folder.path(), file), text).unwrap();
            let before = files(folder.path());

            // The new data is in memory after the first save, but the file is still unknown.
            for json in ["[1]", "[2]"] {
                save(&mut storage, json);
                let reason = "cannot save saves/progress/main: a save is there that this \
                              game did not read at its start. Start the game again to use it"
                    .to_owned();
                assert_eq!(write_state(&storage), WriteState::Failed { reason });
                assert_eq!(loaded(&storage), format!("2 {json}"));
            }
            let error = storage
                .delete(&main_slot())
                .expect_err("the store deleted it");
            assert_eq!(
                error.to_string(),
                "cannot delete saves/progress/main: a save is there that this game did not \
                 read at its start. Start the game again to use it"
            );

            assert_eq!(files(folder.path()), before);
        }
    }
}

#[test]
fn a_slot_is_free_again_after_a_delete() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    for json in ["[1]", "[2]"] {
        save(&mut storage, json);
        save(&mut storage, json);
        assert_eq!(write_state(&storage), WriteState::Saved);
        storage.delete(&main_slot()).unwrap();
        assert!(files(folder.path()).is_empty());
    }
    fs::write(main_file(folder.path()), save_text(1, "[9]")).unwrap();

    save(&mut storage, "[3]");

    assert!(matches!(write_state(&storage), WriteState::Failed { .. }));
    assert_eq!(loaded(&open(folder.path(), GAME)), "1 [9]");
}

/// The user folder of a child process of a test.
#[cfg(unix)]
const CHILD_FOLDER: &str = "PHI_STORAGE_TEST_FOLDER";

#[cfg(unix)]
#[test]
#[ignore = "the test of a full disk starts it in a child process"]
fn child_that_has_no_space_for_the_damaged_file() {
    let Some(folder) = std::env::var_os(CHILD_FOLDER) else {
        return;
    };
    let mut storage = open(Path::new(&folder), GAME);
    // Each save tries the copy first, so the slot stays blocked.
    for json in ["[1]", "[2]"] {
        save(&mut storage, json);
        let reason = "cannot save saves/progress/main: Phi cannot copy the old save \
                      there (file too large)"
            .to_owned();
        assert_eq!(write_state(&storage), WriteState::Failed { reason });
    }
}

#[cfg(unix)]
#[test]
fn a_damaged_file_that_has_no_space_for_its_copy_blocks_the_slot() {
    let damaged = "x".repeat(100_000);
    let folder = folder_with(&[("main.json", &damaged)]);

    // The limit on the size of a file refuses the copy and accepts the small new save.
    let child = Command::new("sh")
        .args(["-c", r#"trap '' XFSZ; ulimit -f 8; exec "$0" "$@""#])
        .arg(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "--nocapture"])
        .arg("child_that_has_no_space_for_the_damaged_file")
        .env(CHILD_FOLDER, folder.path())
        .output()
        .unwrap();

    let output = String::from_utf8_lossy(&child.stdout);
    assert!(output.contains("1 passed"), "{output}");
    assert!(child.status.success(), "{output}");
    let left = files(folder.path());
    assert_eq!(left["main.json"], damaged);
    assert_eq!(left.len(), 1, "{:?}", left.keys());

    // The slot takes a save again when there is space.
    let mut storage = open(folder.path(), GAME);
    save(&mut storage, "[3]");
    assert_eq!(files(folder.path())["main.bad.json"], damaged);
    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [3]");
}

#[test]
fn a_delete_ends_the_save_that_waits_and_keeps_the_damaged_copies() {
    let folder = folder_with(&[("main.json", DAMAGED)]);
    let mut storage = open(folder.path(), GAME);
    save(&mut storage, "[1]");
    for json in ["[2]", "[3]", "[4]"] {
        storage.write(main_slot(), data(2, json)).unwrap();
    }

    storage.delete(&main_slot()).unwrap();
    storage.finish();

    assert_eq!(loaded(&storage), "new");
    let names: Vec<String> = files(folder.path()).into_keys().collect();
    assert_eq!(names, ["main.bad.json"]);

    // The slot is free also for a lower version.
    storage.write(main_slot(), data(1, "[5]")).unwrap();
    storage.finish();
    assert_eq!(loaded(&open(folder.path(), GAME)), "1 [5]");
}

#[test]
fn a_save_that_the_game_cannot_use_is_a_damaged_save() {
    let [main, backup] = ["[2]", "[1]"].map(|json| save_text(1, json));
    let folder = folder_with(&[("main.json", &main), ("main.bak.json", &backup)]);
    let mut storage = open(folder.path(), GAME);

    storage.mark_damaged(&main_slot());

    // A corrected game can load the file again, so it stays until the first save.
    assert_eq!(loaded(&storage), "1 [1]");
    assert_eq!(loaded(&open(folder.path(), GAME)), "1 [2]");

    for json in ["[3]", "[4]"] {
        save(&mut storage, json);
    }
    let files = files(folder.path());
    assert_eq!(files["main.bad.json"], main);
    assert_eq!(files.len(), 3);
    assert_eq!(loaded(&open(folder.path(), GAME)), "2 [4]");
}

#[test]
fn a_save_that_the_game_cannot_use_in_memory_is_a_damaged_save() {
    let mut storage = Storage::open(StorageTarget::Memory, GAME);
    save(&mut storage, "[1]");

    storage.mark_damaged(&main_slot());
    assert_eq!(loaded(&storage), "recovered");

    save(&mut storage, "[2]");
    assert_eq!(loaded(&storage), "2 [2]");
}

#[test]
fn the_next_save_copies_both_saves_that_the_game_cannot_use() {
    let [main, backup] = ["[2]", "[1]"].map(|json| save_text(1, json));
    let folder = folder_with(&[("main.json", &main), ("main.bak.json", &backup)]);
    let mut storage = open(folder.path(), GAME);

    storage.mark_damaged(&main_slot());
    storage.mark_damaged(&main_slot());
    assert_eq!(loaded(&storage), "recovered");

    save(&mut storage, "[3]");
    let files = files(folder.path());
    assert_eq!(files["main.bad.json"], main);
    assert_eq!(files["main.bad-2.json"], backup);
    assert_eq!(files["main.bak.json"], backup);
}

#[test]
fn a_mark_during_a_write_is_for_the_new_save() {
    let [main, backup] = ["[2]", "[1]"].map(|json| save_text(1, json));
    let folder = folder_with(&[("main.json", &main), ("main.bak.json", &backup)]);
    let mut storage = open(folder.path(), GAME);

    storage.write(main_slot(), data(2, "[3]")).unwrap();
    storage.mark_damaged(&main_slot());
    storage.finish();

    // The write made the save before it the backup.
    assert_eq!(loaded(&storage), "1 [2]");

    save(&mut storage, "[4]");
    let left = files(folder.path());
    assert_eq!(left["main.bak.json"], main);
    assert!(left["main.bad.json"].contains("[3]"), "{left:?}");
    assert_eq!(left.len(), 3);
    storage.mark_damaged(&main_slot());
    assert_eq!(loaded(&storage), "1 [2]");
}

#[cfg(unix)]
#[test]
fn a_mark_stays_when_the_next_save_fails() {
    use std::os::unix::fs::PermissionsExt;

    let [main, backup] = ["[2]", "[1]"].map(|json| save_text(1, json));
    let folder = folder_with(&[("main.json", &main), ("main.bak.json", &backup)]);
    let saves = beside(folder.path(), "");
    let set_mode = |mode| fs::set_permissions(&saves, fs::Permissions::from_mode(mode)).unwrap();
    let mut storage = open(folder.path(), GAME);

    storage.mark_damaged(&main_slot());
    set_mode(0o555);
    save(&mut storage, "[3]");
    set_mode(0o755);
    storage.mark_damaged(&main_slot());
    save(&mut storage, "[4]");

    let files = files(folder.path());
    assert_eq!(files["main.bad.json"], main);
    assert_eq!(files["main.bak.json"], backup);
}

#[test]
fn a_refused_backup_stays_in_a_bad_file_after_later_saves() {
    let backup = save_text(1, "[1]");
    for (main, bad) in [(None, vec![]), (Some(DAMAGED), vec![DAMAGED])] {
        let mut present = vec![("main.bak.json", &*backup)];
        present.extend(main.map(|text| ("main.json", text)));
        let folder = folder_with(&present);
        let mut storage = open(folder.path(), GAME);

        storage.mark_damaged(&main_slot());
        assert_eq!(loaded(&storage), "recovered");
        for json in ["[2]", "[3]"] {
            save(&mut storage, json);
        }

        let files = files(folder.path());
        let copies: Vec<_> = files
            .iter()
            .filter(|(name, _)| name.contains(".bad"))
            .map(|(_, text)| text.as_str())
            .collect();
        // The names are in the order of the text, so `main.bad-2.json` is before `main.bad.json`.
        let mut expected = vec![backup.as_str()];
        expected.extend(bad);
        assert_eq!(copies, expected);
        assert_eq!(files.len(), expected.len() + 2);
        assert_eq!(loaded(&open(folder.path(), GAME)), "2 [3]");
    }
}

#[test]
fn a_save_that_waits_makes_no_second_copy_of_a_refused_backup() {
    let backup = save_text(1, "[1]");
    let folder = folder_with(&[("main.bak.json", &backup)]);
    let mut storage = open(folder.path(), GAME);

    storage.mark_damaged(&main_slot());
    for json in ["[2]", "[3]"] {
        storage.write(main_slot(), data(2, json)).unwrap();
    }
    storage.finish();

    let files = files(folder.path());
    let names: Vec<_> = files.keys().map(String::as_str).collect();
    assert_eq!(names, ["main.bad.json", "main.bak.json", "main.json"]);
    assert_eq!(files["main.bad.json"], backup);
}

#[test]
fn a_backup_that_is_only_damaged_gets_no_copy() {
    let folder = folder_with(&[("main.bak.json", DAMAGED)]);
    let mut storage = open(folder.path(), GAME);

    for json in ["[2]", "[3]"] {
        save(&mut storage, json);
    }

    let names: Vec<String> = files(folder.path()).into_keys().collect();
    assert_eq!(names, ["main.bak.json", "main.json"]);
}

#[test]
fn a_refused_backup_gets_a_copy_before_a_different_save_replaces_it() {
    let [backup, other] = [save_text(1, "[1]"), save_text(2, "[5]")];
    let folder = folder_with(&[("main.bak.json", &backup)]);
    let mut storage = open(folder.path(), GAME);

    storage.mark_damaged(&main_slot());
    // A different copy of the game saves while this one runs.
    fs::write(main_file(folder.path()), &other).unwrap();
    save(&mut storage, "[2]");

    let files = files(folder.path());
    assert_eq!(files["main.bad.json"], backup);
    assert_eq!(files["main.bak.json"], other);
}
