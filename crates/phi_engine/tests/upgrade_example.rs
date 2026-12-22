//! The upgrade steps in the example of docs/SCRIPTING.md do not lose a save.

use std::fs;

use serde_json::{json, Value};

#[path = "support/save_app.rs"]
mod save_app;
use save_app::{report, start_in, GAME};

/// What the new version of the game gets from a save of version 1 with this data.
fn upgraded(data: &Value) -> Value {
    let user_folder = tempfile::tempdir().unwrap();
    let folder = user_folder.path().join("phi/games").join(GAME);
    let folder = folder.join("saves/records");
    fs::create_dir_all(&folder).unwrap();
    let save = json!({ "phi_save": 1, "version": 1, "data": data });
    fs::write(folder.join("main.json"), save.to_string()).unwrap();

    let app = start_in(user_folder.path(), "ReadRecords", &json!({}));

    let records = report(&app, "records");
    assert_eq!(records["state"], json!({ "state": "upgraded" }));
    records["data"].clone()
}

#[test]
fn the_steps_give_the_data_its_new_form() {
    assert_eq!(
        upgraded(&json!({ "level": 7, "best": 30 })),
        json!({ "highestLevel": 7, "bestSeconds": [30], "hints": true })
    );
}

#[test]
fn a_field_that_an_old_save_does_not_have_gets_its_default() {
    assert_eq!(
        upgraded(&json!({ "best": 30 })),
        json!({ "highestLevel": 1, "bestSeconds": [30], "hints": true })
    );
}
