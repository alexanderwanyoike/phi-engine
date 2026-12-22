//! The store tells which slots changed, so that a script gets only those.

use phi_storage::{SlotId, Storage, WriteState};

mod support;
use support::{data, slot, GAME};

#[path = "support/user_folder.rs"]
mod user_folder;
use user_folder::open;

fn names(storage: &Storage, revision: u64) -> Vec<String> {
    let changed = storage.changed_since(revision);
    changed.map(|(id, _)| id.to_string()).collect()
}

fn write(storage: &mut Storage, id: &SlotId) {
    storage.write(id.clone(), data(1, "{}")).unwrap();
}

#[test]
fn each_change_of_a_slot_gives_the_slot_a_new_revision() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    let (main, pip) = (slot("progress", "main"), slot("progress", "pip"));
    write(&mut storage, &main);
    storage.finish();
    write(&mut storage, &pip);
    let saving = storage.revision();
    assert_eq!(names(&storage, saving), [""; 0]);

    storage.finish();
    // The write ended, so the state of the slot changed.
    assert_eq!(names(&storage, saving), ["saves/progress/pip"]);
    let (_, changed) = storage.changed_since(saving).next().unwrap();
    assert_eq!(changed.write, WriteState::Saved);
    let saved = storage.revision();

    storage.poll();
    assert_eq!(storage.revision(), saved, "nothing changed");

    storage.mark_damaged(&main);
    assert_eq!(names(&storage, saved), ["saves/progress/main"]);
    let marked = storage.revision();

    storage.delete(&pip).unwrap();
    assert_ne!(storage.revision(), marked, "a slot went away");
    assert_eq!(names(&storage, marked), [""; 0]);
}

#[test]
fn the_slots_of_the_start_changed_since_zero() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path(), GAME);
    write(&mut storage, &slot("progress", "main"));
    storage.finish();

    let storage = open(folder.path(), GAME);

    assert_eq!(names(&storage, 0), ["saves/progress/main"]);
}
