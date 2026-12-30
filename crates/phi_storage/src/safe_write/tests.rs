//! A process that ends between two steps of a write leaves the last good save. The steps are
//! private functions, so the store has no switch for this test.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::*;
use crate::game_folder::game_folder;
use crate::loaded_save::LoadedSave;
use crate::save_data::SaveData;
use crate::save_name::SaveName;
use crate::storage::Storage;
use crate::storage_target::StorageTarget;

const GAME: &str = "game";
/// The user folder of the child process, and the step at which it ends.
const FOLDER: &str = "PHI_STORAGE_TEST_FOLDER";
const END_AFTER: &str = "PHI_STORAGE_TEST_END_AFTER";

const NEW_FILE: &str = "new file";
const OLD_SAVE: &str = "old save";
const IN_PLACE: &str = "in place";

fn main_slot() -> SlotId {
    let name = |name: &str| name.parse::<SaveName>().unwrap();
    SlotId {
        file: name("progress"),
        slot: name("main"),
    }
}

fn save_text(json: &str) -> String {
    format!(r#"{{ "phi_save": 1, "version": 1, "data": {json} }}"#)
}

/// The data that a game gets from this user folder.
fn loaded(user_folder: &Path) -> String {
    let data = user_folder.to_owned();
    let storage = Storage::open(
        StorageTarget::Folders {
            config: data.clone(),
            data,
        },
        GAME,
    );
    match storage.load(&main_slot()) {
        Ok(LoadedSave::Good(save)) => save.data.get().to_owned(),
        other => panic!("the save is lost: {other:?}"),
    }
}

#[test]
#[ignore = "the kill test starts it in a child process"]
fn child_that_ends_during_a_write() {
    let (Some(folder), Ok(end)) = (std::env::var_os(FOLDER), std::env::var(END_AFTER)) else {
        return;
    };
    let end_after = |step: &str| {
        if end == step {
            // An exit runs no destructors. An abort would leave a core file for the crash traces of CI.
            std::process::exit(1);
        }
    };
    let folder = SaveFolder::new(&game_folder(Path::new(&folder), GAME));
    let job = WriteJob {
        id: main_slot(),
        version: std::num::NonZeroU32::MIN,
        text: save_text("[3]"),
        refused: Vec::new(),
    };
    let new_file = write_new_file(&folder, &job).unwrap();
    end_after(NEW_FILE);
    // The variable keeps the copies until the process ends.
    let _old_save = keep_old_save(&folder, &job, true).unwrap();
    end_after(OLD_SAVE);
    put_in_place(&folder, &job.id, new_file).unwrap();
    end_after(IN_PLACE);
}

#[test]
fn a_process_that_ends_during_a_write_leaves_the_last_good_save() {
    let good = save_text("[2]");
    for (main, end, expected) in [
        (good.as_str(), NEW_FILE, "[2]"),
        (&good, OLD_SAVE, "[2]"),
        (&good, IN_PLACE, "[3]"),
        ("damaged", NEW_FILE, "[1]"),
        ("damaged", OLD_SAVE, "[1]"),
        ("damaged", IN_PLACE, "[3]"),
    ] {
        let user_folder = tempfile::tempdir().unwrap();
        let folder = SaveFolder::new(&game_folder(user_folder.path(), GAME));
        let id = main_slot();
        fs::create_dir_all(folder.of_slot(&id)).unwrap();
        fs::write(folder.main_file(&id), main).unwrap();
        fs::write(folder.backup_file(&id), save_text("[1]")).unwrap();

        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "--nocapture"])
            .arg("safe_write::tests::child_that_ends_during_a_write")
            .env(FOLDER, user_folder.path())
            .env(END_AFTER, end)
            .output()
            .unwrap();

        let output = String::from_utf8_lossy(&child.stderr);
        assert!(
            !child.status.success(),
            "{main}, {end}: the process did not end early"
        );
        assert!(!output.contains("panicked"), "{main}, {end}: {output}");
        assert_eq!(loaded(user_folder.path()), expected, "{main}, {end}");
    }
}

/// The names of the files after a write that made its copies and then failed.
fn files_after_a_failed_write(files: &[(&str, &str)], refused: &[&str]) -> Vec<String> {
    let user_folder = tempfile::tempdir().unwrap();
    let folder = SaveFolder::new(&game_folder(user_folder.path(), GAME));
    let id = main_slot();
    fs::create_dir_all(folder.of_slot(&id)).unwrap();
    for (name, json) in files {
        fs::write(folder.of_slot(&id).join(name), save_text(json)).unwrap();
    }
    let refused = refused.iter().map(|json| {
        let version = std::num::NonZeroU32::MIN;
        let data = serde_json::value::RawValue::from_string((*json).to_owned()).unwrap();
        SaveData { version, data }.into()
    });
    let job = WriteJob {
        id: id.clone(),
        version: std::num::NonZeroU32::MIN,
        text: save_text("[3]"),
        refused: refused.collect(),
    };

    drop(keep_old_save(&folder, &job, true).unwrap());

    let entries = fs::read_dir(folder.of_slot(&id)).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<_> = names.collect();
    names.sort_unstable();
    names
}

#[test]
fn a_failed_write_leaves_no_copy_of_a_save_that_is_still_in_its_place() {
    let files = [("main.json", "[2]"), ("main.bak.json", "[1]")];
    assert_eq!(
        files_after_a_failed_write(&files, &["[2]", "[1]"]),
        ["main.bak.json", "main.json"]
    );
    // The old save replaced the refused backup, so the copy is the only one.
    assert_eq!(
        files_after_a_failed_write(&files, &["[1]"]),
        ["main.bad.json", "main.bak.json"]
    );
}
