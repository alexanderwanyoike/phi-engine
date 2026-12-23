//! The scripts of the website guide about saves (site/guide/saves.md) do what the guide says.

use std::fs;
use std::path::{Path, PathBuf};

use phi_core::{App, Name, Transform3D};
use serde_json::{json, Value};

#[path = "support/save_app.rs"]
mod save_app;
#[path = "support/styled_text.rs"]
mod styled_text;
#[path = "support/visible_elements.rs"]
mod visible_elements;
use save_app::{finish, start_in, start_scene_in, DT, GAME};
use styled_text::styled_text;

fn slot(user_folder: &Path, slot: &str) -> PathBuf {
    let folder = user_folder.join("phi/games").join(GAME);
    folder.join("saves/levels").join(slot)
}

fn write_slot(user_folder: &Path, file: &str, text: &str) {
    let path = slot(user_folder, file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn save(version: u32, data: &Value) -> String {
    json!({ "phi_save": 1, "version": version, "data": data }).to_string()
}

/// A goal of this level, and a player away from it.
fn goal_scene(level: u32) -> String {
    let transform =
        |x: f32| json!({ "position": [x, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] });
    json!({
        "version": 22,
        "entities": [
            {
                "name": "Goal",
                "transform3d": transform(0.0),
                "body": { "kind": "static" },
                "collider3d": { "sensor": true },
                "scripts": [{ "component": "LevelGoal", "props": { "level": level } }],
            },
            {
                "name": "Player",
                "transform3d": transform(5.0),
                "body": { "kind": "kinematic" },
                "collider3d": {},
            },
        ],
    })
    .to_string()
}

fn move_the_player_into_the_goal(app: &mut App) {
    let names = app.world.query::<Name>();
    let (player, _) = names
        .into_iter()
        .find(|(_, name)| name.0 == "Player")
        .unwrap();
    let transform = app.world.get_component_mut::<Transform3D>(player);
    transform.unwrap().position.x = 0.0;
    app.step_frames(3, DT);
}

/// The save after a player with this old save reaches the goal of `level`.
fn save_after_goal(level: u32, old: &str) -> Value {
    let folder = tempfile::tempdir().unwrap();
    write_slot(folder.path(), "main.json", old);
    let mut app = start_scene_in(folder.path(), goal_scene(level));

    move_the_player_into_the_goal(&mut app);

    assert_eq!(save_app::script_error(&app), None);
    finish(&mut app);
    let text = fs::read_to_string(slot(folder.path(), "main.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn a_goal_opens_the_next_level_in_a_save_of_version_1() {
    let saved = save_after_goal(4, &save(1, &json!({ "level": 2 })));

    assert_eq!(saved["version"], 2);
    assert_eq!(saved["data"], json!({ "highestLevel": 5 }));
}

#[test]
fn a_goal_of_a_lower_level_keeps_the_highest_level() {
    let saved = save_after_goal(1, &save(2, &json!({ "highestLevel": 7 })));

    assert_eq!(saved["data"], json!({ "highestLevel": 7 }));
}

#[test]
fn the_profile_list_shows_the_level_of_each_player_and_tells_about_a_damaged_save() {
    let folder = tempfile::tempdir().unwrap();
    write_slot(folder.path(), "pip.json", &save(1, &json!({ "level": 3 })));
    write_slot(folder.path(), "mara.json", "{ \"phi_save\": 1, \"ver");

    let mut app = start_in(folder.path(), "ProfileList", &json!({}));
    app.tick(DT);

    for text in [
        "pip: level 3",
        "mara: the save was damaged, so a new one starts",
        "noor: level 1",
    ] {
        assert!(styled_text(&app, text).is_some(), "no {text:?}");
    }
}
