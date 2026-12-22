//! The settings file of a game. Each test has a temporary folder of its own, so no test reads or
//! changes the real settings of the user.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use phi_storage::{SettingsFault, SettingsState, Storage, StorageTarget};

const GAME: &str = "Neon Survivors";

/// A form of settings for these tests, because the store does not know the form of the engine.
fn parse(text: &[u8]) -> Result<String, SettingsFault> {
    match text {
        b"newer" => Err(SettingsFault::Newer),
        _ if text.starts_with(b"damaged") => Err(SettingsFault::Damaged {
            reason: "line 1".to_owned(),
        }),
        _ => Ok(String::from_utf8(text.to_vec()).unwrap()),
    }
}

fn check(text: &[u8]) -> Result<(), SettingsFault> {
    parse(text).map(drop)
}

fn open(folder: &Path) -> Storage {
    let path = folder.to_owned();
    Storage::open(StorageTarget::GameFolder { path }, GAME)
}

/// Saves the settings and gives the result after the write.
fn save(storage: &mut Storage, text: &str) -> SettingsState {
    let _ = storage.write_settings(text.to_owned(), check);
    storage.finish();
    storage.settings_state()
}

/// The files of the folder with their text, in the order of their names.
fn files(folder: &Path) -> Vec<(String, String)> {
    let entries = fs::read_dir(folder).unwrap().map(Result::unwrap);
    let mut files: Vec<_> = entries
        .map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read_to_string(entry.path()).unwrap())
        })
        .collect();
    files.sort_unstable();
    files
}

fn assert_files(folder: &Path, expected: &[(&str, &str)]) {
    let expected: Vec<_> = expected
        .iter()
        .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
        .collect();
    assert_eq!(files(folder), expected);
}

fn failure(state: SettingsState) -> String {
    match state {
        SettingsState::Failed { reason } => reason,
        state => panic!("the save did not fail: {state:?}"),
    }
}

#[test]
fn saved_settings_are_there_in_a_new_store() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("test saves");
    let mut storage = open(&path);
    assert_eq!(storage.load_settings(parse), None);
    assert_eq!(storage.settings_state(), SettingsState::None);

    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
    assert_eq!(save(&mut storage, "two"), SettingsState::Saved);

    assert_eq!(open(&path).load_settings(parse).as_deref(), Some("two"));
    assert_files(&path, &[("settings.toml", "two")]);
}

#[test]
fn the_settings_of_a_user_are_in_the_configuration_folder() {
    let folder = tempfile::tempdir().unwrap();
    let target = StorageTarget::Folders {
        config: folder.path().join("config"),
        data: folder.path().join("data"),
    };
    let mut storage = Storage::open(target, "a/b");

    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);

    let file = folder.path().join("config/phi/games/a_b/settings.toml");
    assert_eq!(fs::read_to_string(file).unwrap(), "one");
    assert!(!folder.path().join("data").exists());
}

#[test]
fn the_first_save_keeps_a_file_that_the_game_cannot_use() {
    for (old, kept, second) in [
        ("damaged", "settings.bad.toml", "settings.bad-2.toml"),
        ("newer", "settings.newer.toml", "settings.newer-2.toml"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        fs::write(&file, old).unwrap();

        let mut storage = open(folder.path());
        assert_eq!(storage.load_settings(parse), None);
        assert_files(folder.path(), &[("settings.toml", old)]);

        assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
        assert_eq!(save(&mut storage, "two"), SettingsState::Saved);
        assert_files(folder.path(), &[(kept, old), ("settings.toml", "two")]);

        // The file can also become unusable while the game runs.
        fs::write(&file, old).unwrap();
        assert_eq!(save(&mut storage, "three"), SettingsState::Saved);
        assert_files(
            folder.path(),
            &[(second, old), (kept, old), ("settings.toml", "three")],
        );
    }
}

/// The log tells the person about the error in the file, so the person can correct it while the
/// game runs. The game does not know the new values.
#[test]
fn the_first_save_keeps_a_file_that_a_person_corrected_during_the_run() {
    for (at_start, later, kept) in [
        ("damaged", "corrected", "settings.bad.toml"),
        ("newer", "corrected", "settings.newer.toml"),
        ("damaged", "newer", "settings.newer.toml"),
        ("newer", "damaged", "settings.bad.toml"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        fs::write(&file, at_start).unwrap();
        let mut storage = open(folder.path());
        fs::write(&file, later).unwrap();

        // The second save waits for the first one, and must not copy the file of the first one.
        for text in ["one", "two"] {
            storage.write_settings(text.to_owned(), check).unwrap();
        }
        storage.finish();

        assert_eq!(storage.settings_state(), SettingsState::Saved);
        assert_files(folder.path(), &[(kept, later), ("settings.toml", "two")]);
        assert_eq!(save(&mut storage, "three"), SettingsState::Saved);
        assert_files(folder.path(), &[(kept, later), ("settings.toml", "three")]);
    }
}

#[test]
fn a_first_save_that_fails_does_not_end_the_protection_of_a_corrected_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    fs::write(&file, "damaged").unwrap();
    let mut storage = open(folder.path());
    // Phi cannot read a folder as a file on each system.
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    failure(save(&mut storage, "one"));
    fs::remove_dir(&file).unwrap();
    fs::write(&file, "corrected").unwrap();

    assert_eq!(save(&mut storage, "two"), SettingsState::Saved);

    assert_files(
        folder.path(),
        &[("settings.bad.toml", "corrected"), ("settings.toml", "two")],
    );
}

#[test]
fn a_file_that_phi_could_not_read_at_the_start_stays_for_the_complete_run() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    // Phi cannot read a folder as a file, on each system and for each user.
    fs::create_dir(&file).unwrap();
    let mut storage = open(folder.path());
    assert_eq!(storage.load_settings(parse), None);
    let error = storage
        .write_settings("one".to_owned(), check)
        .expect_err("the store accepted the settings");
    let error = error.to_string();
    assert!(
        error.starts_with("cannot save the settings: Phi cannot read settings.toml"),
        "{error}"
    );
    assert_eq!(failure(storage.settings_state()), error);

    fs::remove_dir(&file).unwrap();
    fs::write(&file, "the choice of the player").unwrap();

    assert_eq!(failure(save(&mut storage, "one")), error);
    assert_files(
        folder.path(),
        &[("settings.toml", "the choice of the player")],
    );
}

#[test]
fn a_file_that_phi_cannot_read_during_the_run_stays_until_a_later_save() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    let mut storage = open(folder.path());
    fs::create_dir(&file).unwrap();

    let reason = failure(save(&mut storage, "one"));
    assert!(reason.contains("cannot read settings.toml"), "{reason}");
    assert!(file.is_dir());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);

    fs::remove_dir(&file).unwrap();
    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
}

#[test]
fn a_file_that_is_too_large_stays() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    let text = "#".repeat(2 * 1024 * 1024);
    fs::write(&file, &text).unwrap();
    let mut storage = open(folder.path());

    let reason = failure(save(&mut storage, "one"));

    assert!(
        reason.contains(&ErrorKind::FileTooLarge.to_string()),
        "{reason}"
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn the_store_writes_no_settings_that_the_next_start_cannot_use() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = open(folder.path());
    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);

    let reason = failure(save(&mut storage, "damaged"));

    assert_eq!(reason, "cannot save the settings: line 1");
    assert_files(folder.path(), &[("settings.toml", "one")]);
}

#[test]
fn settings_in_memory_write_no_file() {
    let mut storage = Storage::default();

    assert_eq!(storage.load_settings(parse), None);
    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
}

#[test]
fn a_user_with_no_home_folder_sees_why_the_settings_are_not_saved() {
    let mut storage = Storage::open(StorageTarget::NoUserFolder, GAME);

    let reason = "cannot save the settings: Phi cannot find the home folder of the user, so the \
                  settings go away when the game closes";
    assert_eq!(failure(save(&mut storage, "one")), reason);
}

#[cfg(unix)]
mod unix {
    use std::fs::{self, OpenOptions, Permissions};
    use std::os::unix::fs::{symlink, PermissionsExt};
    use std::process::Command;

    use phi_storage::SettingsState;

    use super::{assert_files, check, failure, open, parse, save};

    #[test]
    fn a_link_to_a_drive_that_is_not_there_stays() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.toml");
        let target = folder.path().join("drive/settings.toml");
        symlink(&target, &file).unwrap();
        let mut storage = open(folder.path());

        let reason = failure(save(&mut storage, "one"));

        assert!(
            reason.contains("Connect the drive that has the file"),
            "{reason}"
        );
        assert_eq!(fs::read_link(&file).unwrap(), target);
    }

    #[test]
    fn a_folder_that_takes_no_file_keeps_the_old_settings() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("settings.toml"), "damaged").unwrap();
        let mut storage = open(folder.path());
        let set_mode = |mode| {
            fs::set_permissions(folder.path(), Permissions::from_mode(mode)).unwrap();
        };
        set_mode(0o500);
        // The administrator can write to each folder.
        let is_administrator = fs::write(folder.path().join("test"), "").is_ok();

        let state = save(&mut storage, "one");

        set_mode(0o700);
        if !is_administrator {
            assert!(failure(state).starts_with("cannot save the settings: "));
            assert_files(folder.path(), &[("settings.toml", "damaged")]);
        }
    }

    #[test]
    fn the_last_of_the_settings_that_wait_for_a_slow_write_is_on_the_disk_at_the_end() {
        let folder = tempfile::tempdir().unwrap();
        let mut storage = open(folder.path());
        // A named pipe in the place of the file stops the writer until the pipe closes.
        let pipe = folder.path().join("settings.toml");
        assert!(Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success());
        for text in ["one", "two", "three"] {
            storage.write_settings(text.to_owned(), check).unwrap();
            assert_eq!(storage.settings_state(), SettingsState::Saving);
        }
        drop(OpenOptions::new().write(true).open(&pipe).unwrap());

        storage.finish();

        assert_eq!(storage.settings_state(), SettingsState::Saved);
        assert_eq!(
            open(folder.path()).load_settings(parse).as_deref(),
            Some("three")
        );
    }
}
