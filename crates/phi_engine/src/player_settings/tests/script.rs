//! Scripts save and reset the settings of the player.

use std::fs;

use phi_core::App;
use phi_render::RenderPreference;
use phi_storage::Storage;
use serde_json::json;

use super::game::{
    level, report, script_error, settings_file, text_scale, write_settings_file, Game, DT,
};

/// The settings file of a player that changed the text scale and the render level.
const PLAYER: &str = "[render]\nlevel = 'basic'\n[ui]\ntext_scale = 2\n";

fn finish(app: &mut App) {
    app.world.resource_or_default::<Storage>().finish();
}

#[test]
fn a_script_saves_the_text_scale_for_the_next_run() {
    let folder = tempfile::tempdir().unwrap();
    let mut first = Game::new(folder.path())
        .script("SaveTextScale", &json!({ "scale": 1.5 }))
        .start();
    first.tick(DT);
    finish(&mut first);
    first.tick(DT);
    assert_eq!(
        report(&first, "states 2"),
        json!([{ "state": "none" }, { "state": "saving" }, { "state": "saved" }])
    );
    drop(first);

    let mut second = Game::new(folder.path()).start();
    second.tick(DT);

    assert_eq!(
        report(&second, "text scale"),
        json!({ "settings": 1.5, "ui": 1.5 })
    );
}

#[test]
fn a_script_gets_the_reason_of_a_failed_save() {
    let folder = tempfile::tempdir().unwrap();
    // Phi cannot read a folder as a file on each system.
    fs::create_dir(folder.path().join("settings.toml")).unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveTextScale", &json!({ "scale": 1.5 }))
        .start();

    app.tick(DT);
    finish(&mut app);
    app.tick(DT);

    let states = report(&app, "states 2");
    assert_eq!(states[2]["state"], "failed", "{states}");
    let reason = states[2]["reason"].as_str().unwrap();
    assert!(!reason.is_empty());
    assert_eq!(text_scale(&app), 1.5);
    assert_eq!(script_error(&app), None);
}

#[test]
fn a_script_resets_the_settings_and_changes_no_file() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path())
        .script("ResetSettings", &json!({}))
        .start();

    app.tick(DT);
    finish(&mut app);

    let state = json!({ "state": "none" });
    assert_eq!(
        report(&app, "reset"),
        json!({ "before": 2, "after": 1, "state": state })
    );
    assert_eq!(text_scale(&app), 1.0);
    assert_eq!(level(&app), RenderPreference::Auto);
    assert_eq!(settings_file(folder.path()), PLAYER);
}

#[test]
fn a_save_after_a_reset_writes_the_start_values() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path())
        .script("ResetSettings", &json!({ "save": true }))
        .start();

    app.tick(DT);
    finish(&mut app);

    let text = settings_file(folder.path());
    assert!(text.contains("text_scale = 1.0"), "{text}");
    assert!(text.contains("level = \"auto\""), "{text}");
}

/// A page has no next step after a script error, so the choice of the player must not wait.
#[test]
fn a_save_in_a_step_that_fails_keeps_the_changes_before_it() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), PLAYER);
    let mut app = Game::new(folder.path())
        .script("SaveInFailedStep", &json!({}))
        .start();

    app.tick(DT);
    finish(&mut app);

    let error = script_error(&app).expect("the first step fails");
    assert!(error.contains("This step fails."), "{error}");
    let text = settings_file(folder.path());
    assert!(text.contains("text_scale = 1.5"), "{text}");
    assert!(text.contains("level = \"auto\""), "{text}");
    app.tick(DT);
    assert_eq!(
        report(&app, "after a failed step"),
        json!({ "textScale": 1.5 })
    );
}

/// An `await` and a timer run a script between two steps, where Rust gets no commands from it.
#[test]
fn a_call_between_two_steps_gives_an_error_and_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveBetweenSteps", &json!({}))
        .start();

    app.tick(DT);
    app.tick(DT);
    app.tick(DT);
    finish(&mut app);

    let errors = ["textScale", "save()", "reset()"].map(|call| {
        format!("Error: Use Settings.{call} during a game step, such as in onStart().")
    });
    assert_eq!(
        report(&app, "between"),
        json!({ "errors": errors, "textScale": 1, "state": { "state": "none" } })
    );
    assert!(!folder.path().join("settings.toml").exists());
}
