//! Scripts save and load their data in the store of the game.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name};
use phi_engine::storage::{Storage, StorageTarget};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
const GAME: &str = "Script saves";

/// The game with one entity that has the script `component`, before its first frame. Its saves
/// are in memory.
fn build(component: &str, props: &Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_saves/scripts/index.ts");
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Saves",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    });
    LoadedProject::from_sources(
        &format!("[project]\nname = '{GAME}'\nentry_scene = 'scenes/main.scn'\n"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

/// A start of the game with its saves in the folder of a user, after one frame.
fn start_in(user_folder: &Path, component: &str, props: &Value) -> App {
    let mut app = build(component, props);
    let target = StorageTarget::Folders {
        data: user_folder.to_owned(),
    };
    app.insert_resource(Storage::open(target, GAME));
    app.tick(DT);
    assert_eq!(script_error(&app), None);
    app
}

fn finish(app: &mut App) {
    app.world.get_resource_mut::<Storage>().unwrap().finish();
}

/// The values that a script reported in the name of an entity, after `label`.
fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let entities = app.world.entities().into_iter();
    let mut names = entities.filter_map(|entity| app.world.get_component::<Name>(entity));
    let json = names.find_map(|name| name.0.strip_prefix(&prefix));
    serde_json::from_str(json.unwrap_or_else(|| panic!("no report {label}"))).unwrap()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn a_script_loads_the_data_that_the_last_run_saved() {
    let user_folder = tempfile::tempdir().unwrap();
    let mut first = start_in(user_folder.path(), "SaveLevel", &json!({ "level": 4 }));
    finish(&mut first);
    drop(first);

    let second = start_in(user_folder.path(), "ReadSave", &json!({}));

    assert_eq!(
        report(&second, "save"),
        json!({
            "state": { "state": "loaded" },
            "data": { "level": 4, "times": [81.2] },
            "slots": ["main"],
        })
    );
}
