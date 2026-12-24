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
