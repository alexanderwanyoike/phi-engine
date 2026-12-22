use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::process::Command;
use std::thread;
use std::time::Duration;

use phi_test_log::log_text;

use super::Writer;
use crate::save_folder::SaveFolder;
use crate::settings_folder::SettingsFolder;
use crate::slot_id::SlotId;
use crate::write_job::WriteJob;

/// Waits for a write that the disk holds for `write_time`, and gives the log.
fn log_of_finish(write_time: Duration, warn_after: Duration) -> String {
    let game_folder = tempfile::tempdir().unwrap();
    let id = SlotId {
        file: "progress".parse().unwrap(),
        slot: "main".parse().unwrap(),
    };
    // A named pipe in the place of the file stops the writer until the pipe closes.
    let saves = game_folder.path().join("saves");
    let pipe = saves.join("progress/main.json");
    fs::create_dir_all(pipe.parent().unwrap()).unwrap();
    assert!(Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap()
        .success());
    let folder = SaveFolder::new(game_folder.path());
    let settings = SettingsFolder::new(game_folder.path().to_owned());
    let mut writer = Writer::new(folder, settings, BTreeSet::new());
    writer.write(WriteJob {
        id,
        version: 1.try_into().unwrap(),
        text: r#"{ "phi_save": 1, "version": 1, "data": {} }"#.to_owned(),
        refused: Vec::new(),
    });
    let held = OpenOptions::new().write(true).open(&pipe).unwrap();
    let slow_disk = thread::spawn(move || {
        thread::sleep(write_time);
        drop(held);
    });

    let log = log_text(|| {
        let ends = writer.finish_and_warn_after(warn_after);
        assert_eq!(ends.len(), 1, "it waited for the write");
    });
    slow_disk.join().unwrap();
    log
}

#[test]
fn a_long_wait_for_the_last_saves_logs_one_warning() {
    let log = log_of_finish(Duration::from_millis(300), Duration::from_millis(20));

    assert_eq!(log.matches("WARN").count(), 1, "{log}");
    assert!(log.contains("saves/progress/main"), "{log}");
}

#[test]
fn a_short_wait_for_the_last_saves_logs_nothing() {
    let log = log_of_finish(Duration::from_millis(20), Duration::from_secs(60));

    assert_eq!(log, "");
}
