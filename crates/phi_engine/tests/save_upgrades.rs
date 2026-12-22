//! A new version of a game gets the data of its old saves through its upgrade steps.

use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};
use tempfile::TempDir;

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{report, start_in, GAME};

/// The user folder of a player who has a save of the journey.
struct Player {
    user_folder: TempDir,
}

impl Player {
    fn with_files(files: &[(&str, &str)]) -> Self {
        let player = Self {
            user_folder: tempfile::tempdir().unwrap(),
        };
        fs::create_dir_all(player.file("")).unwrap();
        for (name, text) in files {
            fs::write(player.file(name), text).unwrap();
        }
        player
    }

    fn file(&self, name: &str) -> PathBuf {
        let game = self.user_folder.path().join("phi/games").join(GAME);
        game.join("saves/journey").join(name)
    }

    /// What the script gets when the player starts the new version of the game.
    fn read_journey(&self) -> Value {
        let app = start_in(self.user_folder.path(), "ReadJourney", &json!({}));
        report(&app, "journey")
    }
}

#[test]
fn data_of_version_1_goes_through_the_steps_2_and_3_in_order() {
    let old = r#"{ "phi_save": 1, "version": 1, "data": { "route": "1", "coins": 9 } }"#;
    let player = Player::with_files(&[("main.json", old)]);

    assert_eq!(
        player.read_journey(),
        json!({ "state": { "state": "upgraded" }, "data": { "route": "1 2 3", "coins": 9 } })
    );
}
