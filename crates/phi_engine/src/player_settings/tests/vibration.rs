//! The vibration strength of the player in the settings file.

use phi_core::App;
use phi_input::Vibration;
use phi_storage::Storage;
use serde_json::json;

use super::game::{report, script_error, settings_file, write_settings_file, Game, DT};

fn finish(app: &mut App) {
    app.world.resource_or_default::<Storage>().finish();
}

fn strength(app: &App) -> f32 {
    app.world
        .get_resource::<Vibration>()
        .unwrap()
        .strength()
        .get()
}

#[test]
fn a_saved_strength_is_there_in_the_first_script_step_of_the_next_start() {
    let folder = tempfile::tempdir().unwrap();
    let mut first = Game::new(folder.path())
        .script("SaveVibration", &json!({ "strength": 0.6 }))
        .start();
    first.tick(DT);
    finish(&mut first);
    drop(first);

    let mut second = Game::new(folder.path())
        .script("ReadVibration", &json!({}))
        .start();
    second.tick(DT);

    assert_eq!(report(&second, "vibration"), json!({ "settings": 0.6 }));
}

#[test]
fn a_file_of_version_2_with_no_input_table_gives_the_full_strength() {
    let folder = tempfile::tempdir().unwrap();
    write_settings_file(folder.path(), "version = 2\n[ui]\ntext_scale = 1.5\n");

    let mut app = Game::new(folder.path()).start();

    assert_eq!(strength(&app), 1.0);
    app.tick(DT);
    assert_eq!(report(&app, "text scale"), json!({ "settings": 1.5 }));
}

/// A page has no next step after a script error, so the choice of the player must not wait.
#[test]
fn a_save_in_a_step_that_fails_writes_the_strength_of_the_step() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .script("SaveVibration", &json!({ "strength": 0.6, "fails": true }))
        .start();

    app.tick(DT);
    finish(&mut app);

    let error = script_error(&app).expect("the first step fails");
    assert!(error.contains("This step fails."), "{error}");
    assert_eq!(strength(&app), 0.6);
    let text = settings_file(folder.path());
    assert!(text.contains("[input]\nvibration = 0.6\n"), "{text}");
}

#[test]
fn a_reset_gives_the_full_strength_at_once_and_changes_no_file() {
    let folder = tempfile::tempdir().unwrap();
    let player = "version = 3\n[input]\nvibration = 0.4\n";
    write_settings_file(folder.path(), player);
    let mut app = Game::new(folder.path())
        .script("ResetVibration", &json!({}))
        .start();
    assert_eq!(strength(&app), 0.4);

    app.tick(DT);
    finish(&mut app);

    assert_eq!(report(&app, "reset"), json!({ "before": 0.4, "after": 1 }));
    assert_eq!(strength(&app), 1.0);
    assert_eq!(settings_file(folder.path()), player);
}
