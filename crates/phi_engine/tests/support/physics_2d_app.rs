//! A project with a 2D scene that runs without a window.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, World};
use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

pub const FIXED_DT: f32 = 1.0 / 60.0;

pub fn transform(position: [f32; 2], rotation: f32, scale: [f32; 2]) -> Value {
    json!({"position": position, "rotation": rotation, "scale": scale, "z": 3})
}

pub fn unit_square() -> Value {
    json!({"rectangle": {"half_extents": [0.5, 0.5]}})
}

pub fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform2d": transform([0.0, -0.5], 0.0, [8.0, 1.0]),
        "collider2d": {"shape": unit_square()}
    })
}

/// A dynamic body that cannot turn, so its height at rest shows the size of its shape.
pub fn falling(position: [f32; 2], scale: [f32; 2], shape: Value) -> Value {
    json!({
        "name": "Falling",
        "transform2d": transform(position, 0.0, scale),
        "body": {"kind": "dynamic", "lock_rotation": true},
        "collider2d": {"shape": shape}
    })
}

pub fn load_project(
    entities: Value,
    settings: &str,
    prefabs: BTreeMap<String, String>,
) -> Result<LoadedProject, ProjectError> {
    let script_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = \"Headless 2D physics\"\n{settings}"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            json!({"version": 7, "entities": entities}).to_string(),
        )]),
        prefabs,
        BTreeMap::new(),
        ScriptSource::Watched(script_path),
    )
}

pub fn build_app(entities: Value, settings: &str) -> App {
    load_project(entities, settings, BTreeMap::new())
        .unwrap()
        .build_app(true)
        .unwrap()
}

pub fn named(world: &World, name: &str) -> Entity {
    world
        .entities()
        .into_iter()
        .find(|&id| world.get_component::<Name>(id).is_some_and(|n| n.0 == name))
        .expect("scene has the named entity")
}

pub fn falling_transform(app: &App) -> Transform2D {
    let entity = named(&app.world, "Falling");
    *app.world.get_component::<Transform2D>(entity).unwrap()
}
