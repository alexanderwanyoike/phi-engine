//! Scripts save the settings of the player.

use std::fs;

use phi_core::App;
use phi_storage::Storage;
use serde_json::json;

use super::game::{report, script_error, settings_file, text_scale, Game, DT};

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

/// A page has no next step after a script error, so the choice of the player must not wait.
#[test]
fn a_save_in_a_step_that_fails_keeps_the_new_text_scale() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveInFailedStep", &json!({}))
        .start();

    app.tick(DT);
    finish(&mut app);

    let error = script_error(&app).expect("the first step fails");
    assert!(error.contains("This step fails."), "{error}");
    let text = settings_file(folder.path());
    assert!(text.contains("text_scale = 1.5"), "{text}");
    app.tick(DT);
    assert_eq!(
        report(&app, "after a failed step"),
        json!({ "textScale": 1.5 })
    );
}

/// An `await` and a timer run a script between two steps, where Rust gets no commands from it.
#[test]
fn a_save_between_two_steps_gives_an_error_and_saves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveBetweenSteps", &json!({}))
        .start();

    app.tick(DT);
    app.tick(DT);
    app.tick(DT);
    finish(&mut app);

    let error = "Error: Use Settings.save() during a game step, such as in onStart().";
    assert_eq!(
        report(&app, "between"),
        json!({ "errors": [error], "state": { "state": "none" } })
    );
    assert!(!folder.path().join("settings.toml").exists());
}
