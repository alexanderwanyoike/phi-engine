//! Scripts see the rig of a model as Rust has it, and start and stop its ragdoll.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name};
use phi_engine::LoadedProject;
use phi_scene::{apply_scene_command, SceneCommand};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const DT: f32 = 1.0 / 60.0;

fn part(bone: &str, joint: bool) -> Value {
    let mut part = json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 });
    if joint {
        part["joint"] = json!({ "kind": "ball", "swing_degrees": 40 });
    }
    part
}

/// Hips with no joint, and Chest and LeftArm on balls.
fn rig() -> Value {
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "parts": [part("Hips", false), part("Chest", true), part("LeftArm", true)]
    })
}

fn enemy(script: &str) -> Value {
    json!({
        "name": "Enemy",
        "transform3d": { "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "scripts": [{ "component": script, "props": {} }],
        "children": [{ "name": "Body", "model": MODEL, "physics_rig": rig() }]
    })
}

fn floor() -> Value {
    json!({
        "name": "Floor",
        "transform3d": { "position": [0, -0.5, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "body": { "kind": "static" },
        "collider3d": { "shape": { "box": { "half_extents": [10, 0.5, 10] } }, "layers": ["world"] }
    })
}

fn build(entities: Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rig_scripts/scripts/index.ts");
    let scene = json!({ "version": 24, "entities": entities });
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Rig scripts'\n[plugins]\nragdoll = true\n[physics]\nlayers = ['parts', \
         'world']\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

fn step(app: &mut App, steps: u32) {
    app.step_frames(steps, DT);
    assert_eq!(script_error(app), None);
}

fn has(app: &App, name: &str) -> bool {
    let names = app.world.query::<Name>();
    names.into_iter().any(|(_, found)| found.0 == name)
}

#[test]
fn a_script_resets_the_interpolation_of_limp_hips_that_another_tool_started() {
    let mut app = build(json!([floor(), enemy("LimpReset")]));
    step(&mut app, 2);
    let id = named(&app, "Body").to_u64();
    apply_scene_command(
        &mut app.world,
        SceneCommand::StartRagdoll {
            id,
            from: None,
            strength: 0.0,
        },
    )
    .unwrap();
    step(&mut app, 5);
    assert!(has(&app, "reset"), "the script made no reset");
}
