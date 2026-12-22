//! A user with no home folder can play, and each save tells that it is only in memory.

use phi_storage::{LoadedSave, Storage, StorageTarget, WriteState};

mod support;
use support::{data, slot, GAME};

#[test]
fn a_save_of_a_user_with_no_home_folder_stays_in_memory() {
    let mut storage = Storage::open(StorageTarget::NoUserFolder, GAME);
    let main = slot("progress", "main");
    assert!(matches!(storage.load(&main).unwrap(), LoadedSave::New));

    for json in ["[1]", "[2]"] {
        storage.write(main.clone(), data(1, json)).unwrap();

        let LoadedSave::Good(save) = storage.load(&main).unwrap() else {
            panic!("the save is not in memory");
        };
        assert_eq!(save.data.get(), json);
        let (_, slot) = storage.slots().next().unwrap();
        let reason = "cannot save saves/progress/main: Phi cannot find the home folder of the \
                      user, so the save goes away when the game closes"
            .to_owned();
        assert_eq!(slot.write, WriteState::Failed { reason });
    }

    storage.delete(&main).unwrap();
    assert_eq!(storage.slots().count(), 0);
}
