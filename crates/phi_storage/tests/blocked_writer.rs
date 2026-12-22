//! Steps of a write that fail while the thread of the writer is busy. A named pipe in the place
//! of a save file stops the thread at a known step, so no test depends on time. Each test has a
//! temporary folder of its own, so no test reads or changes the real saves of the user.
#![cfg(unix)]

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use phi_storage::{SlotId, Storage, WriteState};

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

fn backup_file(folder: &Path) -> PathBuf {
    main_file(folder).with_file_name("main.bak.json")
}

fn make_pipe(path: &Path) {
    let made = Command::new("mkfifo").arg(path).status().unwrap();
    assert!(made.success(), "mkfifo failed");
}

/// Waits until the thread opens the pipe to read it. The thread then waits until this file closes.
fn hold(pipe: &Path) -> File {
    OpenOptions::new().write(true).open(pipe).unwrap()
}

/// The names of the files next to `main.json`, in the order of the alphabet.
fn names(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(main_file(folder).parent().unwrap()).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort_unstable();
    names
}

fn write_state(storage: &Storage, id: &SlotId) -> WriteState {
    let (_, slot) = storage.slots().find(|(other, _)| *other == id).unwrap();
    slot.write.clone()
}

#[test]
fn a_delete_that_fails_keeps_the_save_that_waits() {
    let folder = tempfile::tempdir().unwrap();
    let main = main_file(folder.path());
    let mut storage = open(folder.path(), GAME);
    let pipe = main
        .parent()
        .unwrap()
        .with_file_name("other")
        .join("main.json");
    fs::create_dir_all(pipe.parent().unwrap()).unwrap();
    make_pipe(&pipe);

    let save = |storage: &mut Storage, id, json| storage.write(id, data(1, json)).unwrap();
    save(&mut storage, main_slot(), "[2]");
    save(&mut storage, slot("other", "main"), "[0]");
    // The store did not get the result of the first save, so this one waits.
    save(&mut storage, main_slot(), "[3]");
    let held = hold(&pipe);
    // The system does not delete a folder as a file.
    fs::create_dir(backup_file(folder.path())).unwrap();

    storage
        .delete(&main_slot())
        .expect_err("the delete removed a folder");

    assert_eq!(write_state(&storage, &main_slot()), WriteState::Saving);
    fs::remove_dir(backup_file(folder.path())).unwrap();
    drop(held);
    storage.finish();
    assert_eq!(write_state(&storage, &main_slot()), WriteState::Saved);
    let text = fs::read_to_string(&main).unwrap();
    assert!(text.contains("[3]"), "{text}");
}

#[test]
fn a_save_that_fails_leaves_no_new_copy_of_the_damaged_file() {
    let folder = tempfile::tempdir().unwrap();
    let main = main_file(folder.path());
    fs::create_dir_all(main.parent().unwrap()).unwrap();
    fs::write(&main, "damaged").unwrap();
    fs::write(main.with_file_name("main.bad.json"), "an old copy").unwrap();
    let mut storage = open(folder.path(), GAME);
    let replace_with_pipe = || {
        fs::remove_file(&main).unwrap();
        make_pipe(&main);
    };

    replace_with_pipe();
    storage.write(main_slot(), data(1, "[2]")).unwrap();
    let mut check = hold(&main);
    // The copy opens the file again. With a new pipe, the test knows the two reads apart.
    replace_with_pipe();
    check.write_all(b"damaged").unwrap();
    drop(check);
    let mut copy = hold(&main);
    copy.write_all(b"damaged").unwrap();
    // The system does not put a file in the place of a folder.
    fs::remove_file(&main).unwrap();
    fs::create_dir(&main).unwrap();
    drop(copy);
    storage.finish();

    let state = write_state(&storage, &main_slot());
    assert!(matches!(state, WriteState::Failed { .. }), "{state:?}");
    assert_eq!(names(folder.path()), ["main.bad.json", "main.json"]);
    let old_copy = fs::read_to_string(main.with_file_name("main.bad.json")).unwrap();
    assert_eq!(old_copy, "an old copy");
}
