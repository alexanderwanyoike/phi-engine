//! This test has its own binary, because tracing keeps the interest of a log line for all threads.

use std::fs;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use serde_json::json;

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{start_in, DT, GAME};

struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_save_from_a_newer_game_gives_one_log_line() {
    let user_folder = tempfile::tempdir().unwrap();
    let game = user_folder.path().join("phi/games").join(GAME);
    let slot = game.join("saves/journey");
    fs::create_dir_all(&slot).unwrap();
    let newer = r#"{ "phi_save": 1, "version": 4, "data": { "route": "1" } }"#;
    fs::write(slot.join("main.json"), newer).unwrap();

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let mut app = start_in(user_folder.path(), "ReadJourney", &json!({}));
        for _ in 0..5 {
            app.tick(DT);
        }
    });

    let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    let line = "SaveFile 'journey' slot 'main' has data of version 4, and this game has version 3";
    assert_eq!(log.matches(line).count(), 1, "{log}");
}
