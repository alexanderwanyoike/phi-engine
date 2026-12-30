//! An agent uses the settings of the player with the same functions as the scripts.

use std::fs;

use phi_core::App;
use phi_storage::Storage;
use serde_json::{json, Value};

use super::game::{report, script_error, settings_file, text_scale, write_settings_file, Game, DT};
use crate::rpc::{ProjectFolder, RpcDispatcher};

fn call(app: &mut App, method: &str, params: Value) -> Value {
    // These tests save no capture.
    let folder = ProjectFolder::new(std::env::temp_dir());
    RpcDispatcher::new(64, 64, folder)
        .dispatch(app, method, params)
        .unwrap_or_else(|error| panic!("{method} failed: {error}"))
}

fn finish(app: &mut App) {
    app.world.resource_or_default::<Storage>().finish();
}

#[test]
fn an_agent_saves_the_text_scale_for_the_next_run() {
    let folder = tempfile::tempdir().unwrap();
    let mut first = Game::new(folder.path()).start();

    call(&mut first, "settings.set", json!({ "text_scale": 1.5 }));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    call(&mut first, "settings.save", json!({}));
    finish(&mut first);

    let state = call(&mut first, "settings.state", json!({}));
    assert_eq!(state["save_state"], json!({ "state": "saved" }));
    drop(first);
    let mut second = Game::new(folder.path()).start();
    let next = call(&mut second, "settings.state", json!({}));
    assert_eq!(next["settings"], state["settings"]);
    assert_eq!(next["settings"]["ui"]["text_scale"], 1.5);
}

#[test]
fn the_state_has_each_value_of_the_settings_file() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();

    let state = call(&mut app, "settings.save", json!({}));
    finish(&mut app);

    let file: toml::Table = settings_file(folder.path()).parse().unwrap();
    assert_eq!(state["settings"], json!(file));
}

#[test]
fn a_script_gets_the_text_scale_of_an_agent_in_the_next_step() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("WatchTextScale", &json!({}))
        .start();
    app.tick(DT);
    assert_eq!(report(&app, "step 1"), json!({ "textScale": 1 }));

    call(&mut app, "settings.set", json!({ "text_scale": 1.5 }));
    app.tick(DT);

    assert_eq!(report(&app, "step 2"), json!({ "textScale": 1.5 }));
    assert_eq!(script_error(&app), None);
}

#[test]
fn an_agent_gets_the_values_that_a_script_saved() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveTextScale", &json!({ "scale": 1.5 }))
        .start();
    app.tick(DT);
    finish(&mut app);

    let state = call(&mut app, "settings.state", json!({}));

    assert_eq!(state["settings"]["ui"]["text_scale"], 1.5);
    assert_eq!(state["save_state"], json!({ "state": "saved" }));
}

#[test]
fn a_reset_of_an_agent_gives_the_values_of_phi_toml_and_changes_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let player = "[render]\nlevel = 'basic'\n[ui]\ntext_scale = 2\n";
    write_settings_file(folder.path(), player);
    let mut app = Game::new(folder.path())
        .tables("[render]\nlevel = 'standard'\n")
        .start();
    assert_eq!(text_scale(&app), 2.0);

    let state = call(&mut app, "settings.reset", json!({}));
    finish(&mut app);

    assert_eq!(state["settings"]["ui"]["text_scale"], 1.0);
    assert_eq!(state["settings"]["render"]["level"], "standard");
    assert_eq!(settings_file(folder.path()), player);
}

/// A save before the confirm writes the old window, so the answer must tell the agent to confirm.
#[test]
fn a_reset_that_changes_the_window_tells_an_agent_to_confirm_before_the_save() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), "[display]\nwindow_mode = 'borderless'\n");
    let mut app = Game::new(folder.path()).start();

    let reset = call(&mut app, "settings.reset", json!({}));

    assert_eq!(reset["settings"]["display"]["window_mode"], "borderless");
    let wait = &reset["display"];
    assert_eq!(wait["change"], "waiting");
    assert_eq!(wait["seconds_left"], 15.0);
    assert_eq!(wait["current"]["window_mode"], "windowed");
    let next = wait["next"].as_str().unwrap();
    assert!(next.contains("render.confirm_display"), "{next}");

    call(&mut app, "render.confirm_display", json!({}));
    let saved = call(&mut app, "settings.save", json!({}));
    finish(&mut app);

    assert_eq!(saved["settings"]["display"]["window_mode"], "windowed");
    let file = settings_file(folder.path());
    assert!(file.contains("window_mode = \"windowed\""), "{file}");
    // With no wait, the answer has only the settings and the state of the save.
    let reset = call(&mut app, "settings.reset", json!({}));
    assert_eq!(reset.get("display"), None);
}

#[test]
fn the_state_gives_the_vibration_strength_that_an_agent_set() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();

    call(&mut app, "settings.set", json!({ "vibration": 0.25 }));

    let state = call(&mut app, "settings.state", json!({}));
    assert_eq!(state["settings"]["input"], json!({ "vibration": 0.25 }));
}
