use std::path::{Path, PathBuf};

use phi_core::World;
use phi_storage::{Storage, StorageTarget};
use serde_json::{json, Value};
use tempfile::TempDir;

use super::save_commands::apply;
use crate::script_saves::ScriptSaves;

const MAIN: &str = r#"{ "phi_save": 1, "version": 1, "data": {"level":7} }"#;
const BACKUP: &str = r#"{ "phi_save": 1, "version": 1, "data": {"level":6} }"#;

/// A game that starts with a save and its backup.
struct Game {
    world: World,
    saves: ScriptSaves,
    _user_folder: TempDir,
}

impl Game {
    fn start(backup: &str) -> Self {
        Self::start_with(|file| std::fs::write(file, backup).unwrap())
    }

    fn start_with(make_backup: impl FnOnce(&Path)) -> Self {
        let user_folder = tempfile::tempdir().unwrap();
        let data = user_folder.path().to_owned();
        let slot: PathBuf = data.join("phi/games/Game/saves/progress");
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::write(slot.join("main.json"), MAIN).unwrap();
        make_backup(&slot.join("main.bak.json"));
        let mut world = World::new();
        world.insert_resource(Storage::open(
            StorageTarget::Folders {
                config: data.clone(),
                data,
            },
            "Game",
        ));
        Self {
            world,
            saves: ScriptSaves::default(),
            _user_folder: user_folder,
        }
    }

    /// The slot in the next step data. The scripts accept it.
    fn next_slot(&mut self) -> Value {
        let changes = serde_json::to_value(self.saves.changes(&self.world)).unwrap();
        let storage = self.world.get_resource::<Storage>().unwrap();
        self.saves.accept(Some(storage.revision()));
        changes["changed"][0].clone()
    }

    fn save(&mut self) {
        let save = json!({ "op": "write_save", "file": "progress", "slot": "main", "version": 1, "data": "{\"level\":8}" });
        assert!(apply(&mut self.world, json!([save])).is_empty());
        self.world.get_resource_mut::<Storage>().unwrap().finish();
    }

    fn mark(&mut self) -> Vec<String> {
        let mark = json!({ "op": "mark_save_damaged", "file": "progress", "slot": "main", "reason": "No route" });
        apply(&mut self.world, json!([mark]))
    }
}

fn level(level: u32) -> Value {
    json!({ "version": 1, "data": format!("{{\"level\":{level}}}") })
}

#[test]
fn only_the_first_data_of_the_scripts_has_the_backup() {
    let mut game = Game::start(BACKUP);

    let slot = game.next_slot();
    assert_eq!(slot["save"], level(7));
    assert_eq!(
        slot["backup"],
        json!({ "state": { "state": "loaded" }, "save": level(6) })
    );

    game.save();
    let slot = game.next_slot();
    assert_eq!(slot["save"], level(8));
    assert_eq!(slot.get("backup"), None);
}

#[test]
fn the_first_data_has_no_backup_that_is_damaged_and_tells_if_it_is_newer() {
    let newer = r#"{ "phi_save": 2, "version": 1, "data": {} }"#;
    for (backup, expected) in [
        (newer, Some(json!({ "state": { "state": "newer" } }))),
        ("{", None),
    ] {
        let mut game = Game::start(backup);
        assert_eq!(game.next_slot().get("backup"), expected.as_ref());
    }
}

#[test]
fn a_backup_that_phi_cannot_read_has_its_file_in_the_reason() {
    let mut game = Game::start_with(|file| std::fs::create_dir(file).unwrap());

    let first = game.next_slot()["backup"]["state"].clone();
    assert_eq!(first["state"], json!("failed"));
    let reason = first["reason"].as_str().unwrap();
    assert!(reason.contains("main.bak.json"), "{reason}");

    game.mark();
    assert_eq!(game.next_slot()["state"], first);
}

#[test]
fn a_mark_gives_the_scripts_the_state_of_the_backup_also_after_a_save() {
    for saves in [false, true] {
        let mut game = Game::start(BACKUP);
        if saves {
            game.save();
        }

        assert_eq!(game.mark(), Vec::<String>::new());

        let slot = game.next_slot();
        assert_eq!(slot["state"], json!({ "state": "loaded" }));
        assert_eq!(slot["save"], level(if saves { 7 } else { 6 }));
        assert_eq!(slot.get("backup"), None);

        game.mark();
        assert_eq!(game.next_slot()["state"], json!({ "state": "recovered" }));
    }
}

#[test]
fn a_mark_with_a_bad_name_is_an_error() {
    let mut game = Game::start(BACKUP);
    let mark =
        json!({ "op": "mark_save_damaged", "file": "../other", "slot": "main", "reason": "" });
    assert_eq!(apply(&mut game.world, json!([mark])).len(), 1);
}
