//! The clip pose of a fixed step comes before the physics step of that step (ADR 0025).

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Transform3D};
use phi_engine::LoadedProject;
use phi_physics::PhysicsWorld3D;
use phi_scene::{animator_state, AnimatorState};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/fighter.glb";
const DT: f32 = 1.0 / 60.0;
/// The sensor on the tip bone touches the gate at this X of the bone, half way through step 31.
const GATE_TOUCH: f32 = 30.5 / 60.0;
const SENSOR_HALF_EXTENT: f32 = 0.05;
const GATE_HALF_EXTENT: f32 = 0.5;

/// A model with the one-second clips Punch and Idle. Both move the bone Tip from X 0 to X 1.
fn fighter_glb() -> Vec<u8> {
    let (mut root, mut bytes) = clip_only::clip_only();
    for name in ["Punch", "Idle"] {
        let clip = animation::add_animation(&mut root, Some(name));
        animation::add_track(
            &mut root,
            &mut bytes,
            clip,
            animation::Track {
                node: 0,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            },
        );
    }
    glb::glb(root, bytes)
}

fn script(component: &str, props: Value) -> Value {
    json!({ "component": component, "props": props })
}

fn transform(x: f32, y: f32) -> Value {
    json!({ "position": [x, y, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn cube(half_extent: f32, sensor: bool) -> Value {
    json!({
        "shape": { "box": { "half_extents": [half_extent, half_extent, half_extent] } },
        "sensor": sensor,
    })
}

/// The scripts of the parts of a scene with one fighter. A sensor is on a mount on its tip bone.
#[derive(Default)]
struct Setup {
    fighter: Vec<Value>,
    /// The X of a kinematic gate at the height of the tip bone, and its scripts.
    gate: Option<(f32, Vec<Value>)>,
    /// A kinematic blade below the mount.
    blade: bool,
}

fn start(setup: Setup) -> App {
    let mut mount = json!({
        "name": "Mount",
        "bone_attachment": { "model": "Body", "bone": "Tip" },
        "transform3d": transform(0.0, 0.0),
        "collider3d": cube(SENSOR_HALF_EXTENT, true),
    });
    if setup.blade {
        mount["children"] = json!([{
            "name": "Blade",
            "transform3d": transform(0.0, 0.0),
            "body": { "kind": "kinematic" },
            "collider3d": cube(SENSOR_HALF_EXTENT, false),
        }]);
    }
    let mut entities = vec![json!({
        "name": "Fighter",
        "transform3d": transform(0.0, 0.0),
        "scripts": setup.fighter,
        "children": [
            {
                "name": "Body",
                "model": MODEL,
                "animator": { "markers": { "Punch": { "contact": 0.01 } } },
            },
            mount,
        ],
    })];
    if let Some((x, scripts)) = setup.gate {
        entities.push(json!({
            "name": "Gate",
            "transform3d": transform(x, 1.0),
            "body": { "kind": "kinematic" },
            "collider3d": cube(GATE_HALF_EXTENT, false),
            "scripts": scripts,
        }));
    }
    let scene = json!({ "version": 24, "entities": entities });
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/clip_pose_order/scripts/index.ts");
    let reader = MemoryReader::default();
    reader.insert(MODEL, fighter_glb()).unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Clip pose order'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

/// The gate that the tip bone reaches in step 31, and the scripts on it.
fn far_gate(scripts: Vec<Value>) -> Option<(f32, Vec<Value>)> {
    Some((GATE_TOUCH + SENSOR_HALF_EXTENT + GATE_HALF_EXTENT, scripts))
}

/// A gate that touches the tip bone from the start.
fn near_gate(scripts: Vec<Value>) -> Option<(f32, Vec<Value>)> {
    Some((0.0, scripts))
}

fn step(app: &mut App, steps: u32) {
    app.step_frames(steps, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// The reports of the scripts, in spawn order.
fn reports(app: &App) -> Vec<Value> {
    let mut found: Vec<(u64, Value)> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, name)| Some((entity.to_u64(), serde_json::from_str(&name.0).ok()?)))
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, report)| report).collect()
}

fn reports_with(app: &App, key: &str) -> Vec<Value> {
    reports(app)
        .into_iter()
        .filter(|report| report.get(key).is_some())
        .collect()
}

fn named(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn fighter_state(app: &App) -> AnimatorState {
    animator_state(&app.world, named(app, "Body").to_u64()).unwrap()
}

fn tip_x(app: &App) -> f32 {
    app.world
        .get_component::<Transform3D>(named(app, "Tip"))
        .unwrap()
        .position
        .x
}

fn number(report: &Value, key: &str) -> f32 {
    report[key].as_f64().unwrap() as f32
}

#[test]
fn a_trigger_callback_sees_the_bone_its_mount_and_the_clock_of_the_same_step() {
    let mut app = start(Setup {
        fighter: vec![script("Puncher", json!({}))],
        gate: far_gate(vec![script("PoseProbe", json!({}))]),
        ..Setup::default()
    });
    step(&mut app, 40);

    let enters = reports_with(&app, "step");
    assert_eq!(enters.len(), 1, "{enters:?}");
    let step = number(&enters[0], "step");
    assert!(
        (number(&enters[0], "tip") * 60.0 - step).abs() < 1e-3,
        "{enters:?}"
    );
    assert!(
        (number(&enters[0], "time") * 60.0 - step).abs() < 1e-3,
        "{enters:?}"
    );
    assert!(
        (number(&enters[0], "mount") * 60.0 - step).abs() < 1e-3,
        "{enters:?}"
    );
}

#[test]
fn a_collider_on_a_bone_is_at_the_bone_pose_of_the_same_step() {
    let mut app = start(Setup {
        fighter: vec![script("Puncher", json!({}))],
        gate: far_gate(vec![script("PoseProbe", json!({}))]),
        ..Setup::default()
    });
    step(&mut app, 40);

    let enters = reports_with(&app, "step");
    assert_eq!(enters.len(), 1, "{enters:?}");
    assert_eq!(number(&enters[0], "step"), 31.0, "{enters:?}");
}

#[test]
fn a_clip_from_on_trigger_enter_starts_in_the_next_step() {
    let mut app = start(Setup {
        gate: near_gate(vec![script("TriggerPlayer", json!({ "clip": "Punch" }))]),
        ..Setup::default()
    });
    step(&mut app, 1);
    let state = fighter_state(&app);
    assert_eq!(state.clip.as_deref(), Some("Punch"));
    assert_eq!(state.time, 0.0);

    step(&mut app, 1);
    assert!((fighter_state(&app).time - DT).abs() < 1e-6);
}

#[test]
fn the_marker_of_a_clip_that_on_trigger_enter_replaces_still_arrives() {
    let mut app = start(Setup {
        fighter: vec![script("Puncher", json!({}))],
        gate: near_gate(vec![script("TriggerPlayer", json!({ "clip": "Idle" }))]),
        ..Setup::default()
    });
    step(&mut app, 1);

    assert_eq!(fighter_state(&app).clip.as_deref(), Some("Idle"));
    assert_eq!(reports_with(&app, "contact"), vec![json!({ "contact": 1 })]);
}

#[test]
fn the_marker_of_a_layer_that_on_trigger_enter_stops_still_arrives() {
    let mut app = start(Setup {
        gate: near_gate(vec![script("LayerPuncher", json!({}))]),
        ..Setup::default()
    });
    step(&mut app, 1);

    assert_eq!(reports_with(&app, "contact"), vec![json!({ "contact": 1 })]);
}

#[test]
fn a_kinematic_body_two_levels_below_a_bone_moves_with_its_speed() {
    let mut app = start(Setup {
        fighter: vec![script("Puncher", json!({}))],
        blade: true,
        ..Setup::default()
    });
    step(&mut app, 20);

    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let speed = physics.body(named(&app, "Blade")).unwrap().linvel().x;
    assert!((speed - 1.0).abs() < 1e-3, "{speed}");
}

#[test]
fn a_clip_from_on_fixed_update_keeps_its_step() {
    let mut app = start(Setup {
        fighter: vec![script("StepPuncher", json!({}))],
        ..Setup::default()
    });
    step(&mut app, 1);

    let state = fighter_state(&app);
    assert_eq!(state.clip.as_deref(), Some("Punch"));
    assert!((state.time - DT).abs() < 1e-6);
}

#[test]
fn a_bone_that_on_fixed_update_writes_does_not_reach_the_physics_step() {
    let mut app = start(Setup {
        fighter: vec![
            script("Puncher", json!({})),
            script("TipWriter", json!({ "inFixedUpdate": true })),
        ],
        gate: Some((5.0, vec![script("PoseProbe", json!({}))])),
        ..Setup::default()
    });
    step(&mut app, 10);

    assert_eq!(reports_with(&app, "step"), Vec::<Value>::new());
    assert!((tip_x(&app) - 10.0 * DT).abs() < 1e-5);
}

#[test]
fn a_bone_that_on_trigger_enter_writes_keeps_the_pose_until_the_next_clip_pose() {
    let mut app = start(Setup {
        fighter: vec![script("Puncher", json!({}))],
        gate: near_gate(vec![script("TipWriter", json!({}))]),
        ..Setup::default()
    });
    step(&mut app, 1);
    assert_eq!(tip_x(&app), 5.0);

    step(&mut app, 1);
    assert!((tip_x(&app) - 2.0 * DT).abs() < 1e-5);
}
