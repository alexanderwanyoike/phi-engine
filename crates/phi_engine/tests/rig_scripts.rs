//! Scripts see the rig of a model as Rust has it, and start and stop its ragdoll.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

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
    build_with(entities, scripts)
}

/// A project with the entities and the scripts of the entry file.
fn build_with(entities: Value, scripts: PathBuf) -> App {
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

/// Plain JavaScript that reports the states of the rigs of each step data as the names of the
/// entities that it spawns. After the first rig, it sends a start that Rust refuses, and then it
/// fails one step.
const RIG_RESENDS: &str = r"
globalThis.__phiProtocolVersion = 48;
let calls = 0;
let model = null;
let stage = 'first';
globalThis.__phiStep = (json) => {
  const payload = JSON.parse(json);
  calls += 1;
  model ??= payload.new_entities.find((entity) => entity.name === 'Body')?.id ?? null;
  const rigs = (payload.rig_updates ?? []).map(({ id, rig }) => (id === model ? rig.state : id));
  const commands = [];
  const report = (text) => commands.push({ op: 'spawn', local_id: -calls, name: text });
  if (stage === 'first' && rigs.length > 0) {
    report(`first ${rigs}`);
    stage = 'quiet';
  } else if (stage === 'quiet') {
    report(`quiet ${rigs}`);
    commands.push({ op: 'start_ragdoll', id: model, from: null, strength: 2 });
    stage = 'refused';
  } else if (stage === 'refused') {
    report(`after the refused start ${rigs}`);
    stage = 'fail';
  } else if (stage === 'fail') {
    stage = 'failed';
    throw new Error('this step fails');
  } else if (stage === 'failed') {
    report(`after the failed step ${rigs}`);
    stage = 'done';
  }
  return JSON.stringify(commands);
};
";

#[test]
fn rust_sends_a_rig_again_after_a_refused_start_and_after_a_failed_step() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rig_resends");
    std::fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    std::fs::write(&entry, RIG_RESENDS).unwrap();
    let model = json!({ "name": "Body", "model": MODEL, "physics_rig": rig() });
    let mut app = build_with(json!([floor(), model]), entry);
    app.step_frames(4, DT);
    let mut reports: Vec<(u64, String)> = app
        .world
        .query::<Name>()
        .into_iter()
        .map(|(entity, name)| (entity.to_u64(), name.0.clone()))
        .filter(|(_, name)| {
            name.starts_with("first") || name.starts_with("quiet") || name.starts_with("after")
        })
        .collect();
    reports.sort_unstable();
    let reports: Vec<String> = reports.into_iter().map(|(_, name)| name).collect();
    assert_eq!(
        reports,
        [
            "first off",
            "quiet ",
            "after the refused start off",
            "after the failed step off"
        ]
    );
    let error = script_error(&app).unwrap();
    assert!(
        error.contains("StartRagdoll needs a finite strength from 0 to 1. It got 2."),
        "{error}"
    );
}
