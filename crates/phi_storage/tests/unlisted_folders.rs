//! A folder that Phi cannot list can have good saves, so the store must not write there. Each
//! test has a temporary folder of its own, so no test reads or changes the real saves of the
//! user.
#![cfg(unix)]

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use phi_storage::{LoadedSave, SaveData, SlotId, Storage, StorageTarget, UnseenSaves};

const SAVE: &str = r#"{ "phi_save": 1, "version": 1, "data": "good" }"#;

/// The user folder of a game with the slots `progress/main` and `score/main`.
struct Game {
    user_folder: tempfile::TempDir,
}

impl Game {
    fn new() -> Self {
        let game = Self {
            user_folder: tempfile::tempdir().unwrap(),
        };
        for save in ["progress", "score"] {
            fs::create_dir_all(game.path(save)).unwrap();
            fs::write(game.path(save).join("main.json"), SAVE).unwrap();
        }
        game
    }

    fn path(&self, in_saves: &str) -> PathBuf {
        self.user_folder
            .path()
            .join("phi/games/Game/saves")
            .join(in_saves)
    }

    /// The store that starts while the system refuses the list of this folder and permits all
    /// other access. A user with all permissions, such as root, can always list a folder.
    fn open_with_no_list_of(&self, in_saves: &str) -> Option<Storage> {
        let folder = self.path(in_saves);
        set_mode(&folder, 0o300);
        let storage = fs::read_dir(&folder).is_err().then(|| self.open());
        set_mode(&folder, 0o700);
        if storage.is_none() {
            eprintln!("skipped: this user can list a folder with no read permission");
        }
        storage
    }

    fn open(&self) -> Storage {
        let data = self.user_folder.path().to_owned();
        Storage::open(
            StorageTarget::Folders {
                config: data.clone(),
                data,
            },
            "Game",
        )
    }
}

fn set_mode(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

fn slot(file: &str, slot: &str) -> SlotId {
    SlotId {
        file: file.parse().unwrap(),
        slot: slot.parse().unwrap(),
    }
}

/// The errors of a write and of a delete.
fn refusals(storage: &mut Storage, id: &SlotId) -> [String; 2] {
    let new = SaveData {
        version: 1.try_into().unwrap(),
        data: serde_json::from_str(r#""new""#).unwrap(),
    };
    [storage.write(id.clone(), new), storage.delete(id)].map(|result| match result {
        Ok(()) => "no error".to_owned(),
        Err(error) => error.to_string(),
    })
}

#[test]
fn a_store_that_cannot_list_the_saves_changes_no_slot() {
    let game = Game::new();
    let Some(mut storage) = game.open_with_no_list_of("") else {
        return;
    };

    for id in [slot("progress", "main"), slot("new", "main")] {
        let expected = format!(
            "cannot change {id}: Phi cannot list the folder saves (permission denied). Close \
             other programs that use the folder or correct its permissions, then start the game \
             again"
        );
        assert_eq!(refusals(&mut storage, &id), [&*expected, &*expected]);
    }

    let file = game.path("progress/main.json");
    assert_eq!(fs::read_to_string(file).unwrap(), SAVE);
}

#[test]
fn a_store_that_cannot_list_one_save_changes_only_the_other_saves() {
    let game = Game::new();
    let Some(mut storage) = game.open_with_no_list_of("progress") else {
        return;
    };

    for id in [slot("progress", "main"), slot("progress", "new")] {
        let expected = format!(
            "cannot change {id}: Phi cannot list the folder saves/progress (permission denied). \
             Close other programs that use the folder or correct its permissions, then start the \
             game again"
        );
        assert_eq!(refusals(&mut storage, &id), [&*expected, &*expected]);
    }
    let file = game.path("progress/main.json");
    assert_eq!(fs::read_to_string(file).unwrap(), SAVE);

    // Windows and macOS would use the same folder for this name.
    for error in refusals(&mut storage, &slot("Progress", "main")) {
        assert!(error.contains("only in upper and lower case"), "{error}");
    }

    let score = slot("score", "main");
    assert_eq!(refusals(&mut storage, &score), ["no error", "no error"]);
}

#[test]
fn a_store_that_cannot_list_a_save_keeps_its_backup_and_its_damaged_file() {
    for unlisted in ["", "progress"] {
        let game = Game::new();
        let folder = game.path("progress");
        fs::write(folder.join("main.json"), "damaged").unwrap();
        fs::write(folder.join("main.bak.json"), SAVE).unwrap();
        let Some(mut storage) = game.open_with_no_list_of(unlisted) else {
            return;
        };

        refusals(&mut storage, &slot("progress", "main"));

        // The game must not take the slot as new.
        for id in [slot("progress", "main"), slot("progress", "new")] {
            let load = storage.load(&id).unwrap();
            let reason = ErrorKind::PermissionDenied;
            assert!(
                matches!(load, LoadedSave::Failed { reason: r } if r == reason),
                "{load:?}"
            );
        }
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        let text = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
        assert_eq!(text("main.json"), "damaged");
        assert_eq!(text("main.bak.json"), SAVE);
    }
}

#[test]
fn a_link_to_a_folder_that_is_not_there_is_not_an_empty_save() {
    let game = Game::new();
    let link = game.path("cloud");
    std::os::unix::fs::symlink(game.path("not-connected"), &link).unwrap();
    let mut storage = game.open();

    let expected = "cannot change saves/cloud/main: Phi cannot list the folder saves/cloud \
                    (entity not found). Connect the drive that has the folder, then start the \
                    game again";
    assert_eq!(
        refusals(&mut storage, &slot("cloud", "main")),
        [expected; 2]
    );
    let unseen = UnseenSaves {
        file: Some("cloud".parse().unwrap()),
        reason: "Phi cannot list the folder saves/cloud (entity not found). Connect the drive \
                 that has the folder, then start the game again"
            .to_owned(),
        takes_saves: false,
    };
    assert_eq!(storage.unseen(), [unseen]);
}

#[test]
fn a_store_that_lists_all_folders_has_no_unseen_saves() {
    assert_eq!(Game::new().open().unseen(), []);
}

#[test]
fn a_file_in_the_place_of_a_save_folder_stays() {
    let game = Game::new();
    let file = game.path("notes");
    fs::write(&file, "a file of the player").unwrap();
    let mut storage = game.open();

    let expected = "cannot change saves/notes/main: Phi cannot list the folder saves/notes \
                    (not a directory). Move the file with this name to a different folder, then \
                    start the game again";
    assert_eq!(
        refusals(&mut storage, &slot("notes", "main")),
        [expected; 2]
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "a file of the player");
}

#[test]
fn a_link_to_saves_that_are_not_there_is_not_a_new_player() {
    // The player can move the folder of all saves or the folder of the game to a different drive.
    for moved in ["Game/saves", "Game"] {
        let game = Game::new();
        let games = game.user_folder.path().join("phi/games");
        let link = games.join(moved);
        fs::remove_dir_all(&link).unwrap();
        std::os::unix::fs::symlink(games.join("not-connected"), &link).unwrap();
        let mut storage = game.open();
        let main = slot("progress", "main");

        let load = storage.load(&main).unwrap();
        let reason = ErrorKind::NotFound;
        assert!(
            matches!(load, LoadedSave::Failed { reason: r } if r == reason),
            "{moved}: {load:?}"
        );
        let expected = "cannot change saves/progress/main: Phi cannot list the folder saves \
                        (entity not found). Connect the drive that has the folder, then start \
                        the game again";
        assert_eq!(refusals(&mut storage, &main), [expected; 2]);
        let unseen = storage.unseen();
        assert_eq!(unseen.len(), 1);
        assert_eq!(unseen[0].file, None);
        assert_eq!(
            format!("cannot change {main}: {}", unseen[0].reason),
            expected
        );
    }
}
