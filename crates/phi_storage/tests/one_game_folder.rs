//! A folder that has only the files of one game, such as the folder of `phi run --saves`.

use phi_storage::{LoadedSave, Storage, StorageTarget};

mod support;
use support::{data, slot, GAME};

#[test]
fn a_folder_of_one_game_has_the_saves_with_no_folder_for_the_name_of_the_game() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("test saves");
    let open = || Storage::open(StorageTarget::GameFolder { path: path.clone() }, GAME);
    let main = slot("progress", "main");

    let mut storage = open();
    storage
        .write(main.clone(), data(1, r#"{"level":7}"#))
        .unwrap();
    storage.finish();

    assert!(path.join("saves/progress/main.json").is_file());
    assert!(matches!(
        open().load(&main),
        Ok(LoadedSave::Good(save)) if save.data.get() == r#"{"level":7}"#
    ));
}
