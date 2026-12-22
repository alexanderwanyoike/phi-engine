//! Steps of a write that fail while the thread of the writer is busy. A named pipe in the place
//! of a save file stops the thread at a known step, so no test depends on time. Each test has a
//! temporary folder of its own, so no test reads or changes the real saves of the user.
#![cfg(unix)]

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

use phi_storage::{SlotId, Storage, WriteState};

mod support;
use support::{data, main_file, open, slot, GAME};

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
