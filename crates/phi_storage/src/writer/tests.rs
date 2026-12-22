use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::Writer;
use crate::save_folder::SaveFolder;
use crate::settings_folder::SettingsFolder;
use crate::slot_id::SlotId;
use crate::write_job::WriteJob;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The text that this thread logs in `run`.
fn logged(run: impl FnOnce()) -> String {
    let log = Log::default();
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || output.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let bytes = log.0.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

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

    let log = logged(|| {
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
