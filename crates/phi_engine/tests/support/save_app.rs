//! A game whose scripts save and load data, with its saves in memory or in a temporary folder.

// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name};
use phi_engine::storage::{Storage, StorageTarget};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

pub const DT: f32 = 1.0 / 60.0;
pub const GAME: &str = "Script saves";

/// The game with one entity that has the script `component`, before its first frame. Its saves
/// are in memory.
pub fn build(component: &str, props: &Value) -> App {
    build_scene(scene(component, props))
}

/// The game with this scene, before its first frame. Its saves are in memory.
pub fn build_scene(scene: String) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_saves/scripts/index.ts");
    LoadedProject::from_sources(
        &manifest(),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene)]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

pub fn manifest() -> String {
    format!("[project]\nname = '{GAME}'\nentry_scene = 'scenes/main.scn'\n")
}

pub fn scene(component: &str, props: &Value) -> String {
    json!({
        "version": 22,
        "entities": [{
            "name": "Saves",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    })
    .to_string()
}

/// A start of the game with its saves in the folder of a user, after one frame.
pub fn start_in(user_folder: &Path, component: &str, props: &Value) -> App {
    start_scene_in(user_folder, scene(component, props))
}

/// A start of the game with this scene and its saves in the folder of a user, after one frame.
pub fn start_scene_in(user_folder: &Path, scene: String) -> App {
    let mut app = build_scene(scene);
    let target = StorageTarget::Folders {
        config: user_folder.to_owned(),
        data: user_folder.to_owned(),
    };
    app.insert_resource(Storage::open(target, GAME));
    app.tick(DT);
    assert_eq!(script_error(&app), None);
    app
}

pub fn finish(app: &mut App) {
    app.world.get_resource_mut::<Storage>().unwrap().finish();
}

/// The values that a script reported in the name of an entity, after `label`.
pub fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let entities = app.world.entities().into_iter();
    let mut names = entities.filter_map(|entity| app.world.get_component::<Name>(entity));
    let json = names.find_map(|name| name.0.strip_prefix(&prefix));
    serde_json::from_str(json.unwrap_or_else(|| panic!("no report {label}"))).unwrap()
}

pub fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}
