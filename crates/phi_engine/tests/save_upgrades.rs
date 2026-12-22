//! A new version of a game gets the data of its old saves through its upgrade steps.

use std::fs;
use std::path::PathBuf;

use phi_core::App;
use phi_engine::storage::{Storage, StorageTarget};
use serde_json::{json, Value};
use tempfile::TempDir;

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{build, finish, report, script_error, start_in, DT, GAME};

/// The user folder of a player who has a save of the journey.
struct Player {
    user_folder: TempDir,
}

impl Player {
    fn with_files(files: &[(&str, &str)]) -> Self {
        let player = Self {
            user_folder: tempfile::tempdir().unwrap(),
        };
        fs::create_dir_all(player.path("")).unwrap();
        for (name, text) in files {
            fs::write(player.path(name), text).unwrap();
        }
        player
    }

    fn path(&self, name: &str) -> PathBuf {
        let game = self.user_folder.path().join("phi/games").join(GAME);
        game.join("saves/journey").join(name)
    }

    fn open_storage(&self) -> Storage {
        let data = self.user_folder.path().to_owned();
        Storage::open(
            StorageTarget::Folders {
                config: data.clone(),
                data,
            },
            GAME,
        )
    }

    /// The names and the texts of the files of the save.
    fn files(&self) -> Vec<(String, String)> {
        let entries = fs::read_dir(self.path("")).unwrap();
        let mut files: Vec<_> = entries
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_str().unwrap().to_owned();
                (name, fs::read_to_string(path).unwrap())
            })
            .collect();
        files.sort_unstable();
        files
    }

    /// A start of the new version of the game, after three frames and the end of its writes.
    fn start(&self, props: &Value) -> App {
        let mut app = start_in(self.user_folder.path(), "ReadJourney", props);
        app.tick(DT);
        app.tick(DT);
        finish(&mut app);
        app
    }

    /// What the script gets when the player starts the new version of the game.
    fn read_journey(&self, props: &Value) -> Value {
        report(&self.start(props), "journey")
    }
}

/// A start of the game with its saves in memory, after one frame.
fn start(component: &str) -> App {
    let mut app = build(component, &json!({}));
    app.tick(DT);
    app
}

/// The text of a file with this version and route.
fn save(version: u32, route: &str) -> String {
    json!({ "phi_save": 1, "version": version, "data": { "route": route, "coins": 9 } }).to_string()
}

fn journey(state: &str, route: &str, coins: u32) -> Value {
    json!({ "state": { "state": state }, "data": { "route": route, "coins": coins } })
}

fn owned(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(name, text): &(&str, &str)| ((*name).to_owned(), (*text).to_owned());
    files.iter().map(owned).collect()
}

#[test]
fn data_of_version_1_goes_through_the_steps_2_and_3_in_order() {
    let player = Player::with_files(&[("main.json", &save(1, "1"))]);

    let app = player.start(&json!({}));

    assert_eq!(report(&app, "journey"), journey("upgraded", "1 2 3", 9));
    assert_eq!(report(&app, "later"), journey("upgraded", "1 2 3", 9));
    assert_eq!(
        report(&app, "steps"),
        json!([2, 3]),
        "each step ran one time"
    );
}

#[test]
fn the_files_change_only_with_the_next_save() {
    let old = save(1, "1");
    let player = Player::with_files(&[("main.json", &old)]);

    player.start(&json!({}));
    assert_eq!(player.files(), owned(&[("main.json", &old)]));

    player.start(&json!({ "save": true }));
    let files = player.files();
    assert_eq!(files[0], ("main.bak.json".to_owned(), old));
    assert_eq!(files.len(), 2);
    assert_eq!(
        player.read_journey(&json!({})),
        journey("loaded", "saved", 1)
    );
}

#[test]
fn a_missing_field_gets_its_default_value_in_each_version() {
    for (version, state, route) in [(1, "upgraded", "1 2 3"), (3, "loaded", "1")] {
        let file = json!({ "phi_save": 1, "version": version, "data": { "route": "1" } });
        let player = Player::with_files(&[("main.json", &file.to_string())]);

        assert_eq!(player.read_journey(&json!({})), journey(state, route, 5));
    }
}

#[test]
fn a_missing_upgrade_step_gives_an_error_with_an_example() {
    let app = start("UpgradeMessages");
    let missing = |step: u32| {
        format!(
            "Error: SaveFile 'steps' has no upgrade step {step}. Add \
             `{step}: (old) => ({{ ...old }})`."
        )
    };
    assert_eq!(
        report(&app, "missing"),
        json!([missing(2), missing(3), missing(2), missing(2)])
    );
}

#[test]
fn an_upgrade_step_that_does_not_go_with_the_version_gives_an_error() {
    let app = start("UpgradeMessages");
    assert_eq!(
        report(&app, "other"),
        json!([
            "Error: SaveFile 'steps' has version 3 and an upgrade step '4'. The steps go from 2 \
             to the version.",
            "Error: SaveFile 'steps' has version 2 and an upgrade step '1'. The steps go from 2 \
             to the version.",
            "TypeError: SaveFile 'steps' needs an object as its upgrades, such as \
             { 2: (old) => ({ ...old }) }. It got an array of 1 values.",
            "no error",
            "Error: SaveFile.define got the name 'steps' two times with different options. Define \
             it in one module, and import it from there.",
            "no error",
        ])
    );
}

/// The routes of the last save and of the save before it.
const NEWEST: &str = "newest";
const BEFORE: &str = "before";

#[test]
fn a_step_that_throws_gives_the_backup() {
    for (backup, state, route) in [
        (save(2, BEFORE), "upgraded", "before 3"),
        (save(3, BEFORE), "loaded", "before"),
    ] {
        let player =
            Player::with_files(&[("main.bak.json", &backup), ("main.json", &save(1, NEWEST))]);
        let before = player.files();

        let app = player.start(&json!({ "faulty": 2 }));

        assert_eq!(report(&app, "journey"), journey(state, route, 9));
        assert_eq!(report(&app, "later"), journey(state, route, 9));
        assert_eq!(player.files(), before, "a load changes no file");
        // The corrected game gets the newest save.
        assert_eq!(
            player.read_journey(&json!({})),
            journey("upgraded", "newest 2 3", 9)
        );
    }
}

#[test]
fn a_step_that_throws_with_no_other_copy_gives_the_defaults_with_the_state_recovered() {
    let newest = save(1, NEWEST);
    let only_main = vec![("main.json", newest.as_str())];
    let backup = save(1, BEFORE);
    let with_old_backup = vec![("main.bak.json", backup.as_str()), only_main[0]];
    for files in [only_main, with_old_backup] {
        let player = Player::with_files(&files);

        let app = player.start(&json!({ "faulty": 2 }));

        assert_eq!(report(&app, "journey"), journey("recovered", "start", 5));
        assert_eq!(report(&app, "later"), journey("recovered", "start", 5));
        assert_eq!(player.files(), owned(&files));
        assert_eq!(
            player.read_journey(&json!({})),
            journey("upgraded", "newest 2 3", 9)
        );
    }
}

#[test]
fn a_save_after_a_step_that_throws_keeps_the_newest_save_with_a_bad_name() {
    let newest = save(1, NEWEST);
    let backup = save(3, BEFORE);
    let files = [("main.bak.json", backup.as_str()), ("main.json", &newest)];
    let player = Player::with_files(&files);

    player.start(&json!({ "faulty": 2, "save": true }));

    let files = player.files();
    assert_eq!(files[0], ("main.bad.json".to_owned(), newest.clone()));
    assert_eq!(files[1], ("main.bak.json".to_owned(), backup));
    assert_eq!(files.len(), 3);
    assert_eq!(
        player.read_journey(&json!({})),
        journey("loaded", "saved", 1)
    );
}

#[test]
fn a_backup_that_a_step_refused_stays_after_two_saves() {
    let backup = save(1, BEFORE);
    let player = Player::with_files(&[("main.bak.json", &backup)]);

    for state in ["recovered", "loaded"] {
        let app = player.start(&json!({ "faulty": 2, "save": true }));
        assert_eq!(report(&app, "journey")["state"]["state"], state);
    }

    let files = player.files();
    assert_eq!(files[0], ("main.bad.json".to_owned(), backup));
    assert_eq!(files.len(), 3);
}

#[test]
fn a_script_error_after_a_step_that_throws_keeps_the_same_files() {
    let newest = save(1, NEWEST);
    let backup = save(3, BEFORE);
    let player = Player::with_files(&[("main.bak.json", &backup), ("main.json", &newest)]);
    let props = json!({ "faulty": 2, "save": true, "fail": true });

    let mut app = build("ReadJourney", &props);
    app.insert_resource(player.open_storage());
    app.tick(DT);
    assert!(script_error(&app).unwrap().contains("This step fails."));
    finish(&mut app);

    let files = player.files();
    assert_eq!(files[0], ("main.bad.json".to_owned(), newest));
    assert_eq!(files[1], ("main.bak.json".to_owned(), backup));
}

#[test]
fn a_newer_backup_stays_after_a_step_that_throws() {
    let newer_phi = r#"{ "phi_save": 2, "version": 1, "data": {} }"#.to_owned();
    for backup in [save(4, BEFORE), newer_phi] {
        let player =
            Player::with_files(&[("main.bak.json", &backup), ("main.json", &save(1, NEWEST))]);
        let before = player.files();

        let app = player.start(&json!({ "faulty": 2, "save": true }));

        assert_eq!(report(&app, "journey"), journey("newer", "start", 5));
        assert_eq!(report(&app, "later"), journey("newer", "start", 5));
        assert_eq!(player.files(), before);
    }
}

#[test]
fn a_step_that_gives_nothing_or_uses_its_save_is_a_step_that_fails() {
    for fault in ["gives nothing", "uses its save"] {
        let player = Player::with_files(&[("main.json", &save(1, NEWEST))]);

        let props = json!({ "faulty": 3, "fault": fault });

        let expected = journey("recovered", "start", 5);
        assert_eq!(player.read_journey(&props), expected, "{fault}");
    }
}

#[test]
fn a_step_that_fails_with_half_an_emoji_does_not_stop_the_next_save() {
    let newest = save(1, NEWEST);
    let player = Player::with_files(&[("main.json", &newest)]);

    player.start(&json!({ "faulty": 2, "fault": "cuts an emoji", "save": true }));

    let files = player.files();
    assert_eq!(files[0], ("main.bad.json".to_owned(), newest));
    assert_eq!(
        player.read_journey(&json!({})),
        journey("loaded", "saved", 1)
    );
}

#[test]
fn a_step_that_fails_for_one_slot_leaves_the_other_slot() {
    let pip = save(1, "pip");
    let player = Player::with_files(&[("main.json", &save(1, NEWEST)), ("pip.json", &pip)]);

    let mut app = start_in(player.user_folder.path(), "ReadTwoJourneys", &json!({}));
    finish(&mut app);

    assert_eq!(report(&app, "main"), journey("recovered", "start", 5));
    assert_eq!(report(&app, "pip"), journey("upgraded", "pip 2 3", 9));
    let names: Vec<_> = player.files().into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["main.bad.json", "main.json", "pip.json"]);
    assert_eq!(player.files()[2].1, pip);
}

#[test]
fn a_save_from_a_newer_game_stays_until_a_delete() {
    let newer = save(4, "newer");
    let player = Player::with_files(&[("main.json", &newer)]);

    let app = player.start(&json!({ "save": true }));
    assert_eq!(report(&app, "journey"), journey("newer", "start", 5));
    assert_eq!(report(&app, "later"), journey("newer", "start", 5));
    assert_eq!(player.files(), owned(&[("main.json", &newer)]));

    player.start(&json!({ "delete": true, "save": true }));
    assert_eq!(
        player.read_journey(&json!({})),
        journey("loaded", "saved", 1)
    );
}
