use std::fs;

use serde_json::json;

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{start_in, DT, GAME};

#[test]
fn a_save_from_a_newer_game_gives_one_log_line() {
    let user_folder = tempfile::tempdir().unwrap();
    let game = user_folder.path().join("phi/games").join(GAME);
    let slot = game.join("saves/journey");
    fs::create_dir_all(&slot).unwrap();
    let newer = r#"{ "phi_save": 1, "version": 4, "data": { "route": "1" } }"#;
    fs::write(slot.join("main.json"), newer).unwrap();

    let log = phi_test_log::log_text(|| {
        let mut app = start_in(user_folder.path(), "ReadJourney", &json!({}));
        for _ in 0..5 {
            app.tick(DT);
        }
    });

    let line = "SaveFile 'journey' slot 'main' has data of version 4, and this game has version 3";
    assert_eq!(log.matches(line).count(), 1, "{log}");
}
