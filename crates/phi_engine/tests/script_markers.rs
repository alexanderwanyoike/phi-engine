//! Scripts get `onMarker` callbacks in the fixed step in which the clock passes the marker.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_scene::{animator_state, AnimatorState};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/fighter.glb";
const DT: f32 = 1.0 / 60.0;

/// A model with the one-second clips Punch and Idle.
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

/// The game with one fighter, its script components and the markers of the Punch clip of its
/// body.
fn start(components: &[&str], markers: Value) -> App {
    start_fighter(components, markers, json!({}))
}

/// As `start`, with the `fields` added to the fighter entity.
fn start_fighter(components: &[&str], markers: Value, fields: Value) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_markers/scripts/index.ts");
    let scripts_json: Vec<Value> = components
        .iter()
        .map(|component| json!({ "component": component, "props": {} }))
        .collect();
    let mut fighter = json!({
        "name": "Fighter",
        "transform3d": { "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "scripts": scripts_json,
        "children": [{
            "name": "Body",
            "model": MODEL,
            "animator": { "markers": { "Punch": markers } },
        }],
    });
    for (key, value) in fields.as_object().unwrap() {
        fighter[key] = value.clone();
    }
    let scene = json!({ "version": 23, "entities": [fighter] });
    let reader = MemoryReader::default();
    reader.insert(MODEL, fighter_glb()).unwrap();
    LoadedProject::from_sources(
        "[project]\nname = 'Script markers'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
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

fn body_state(app: &App) -> AnimatorState {
    let (body, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Body")
        .unwrap();
    animator_state(&app.world, body.to_u64()).unwrap()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn a_contact_callback_runs_in_the_fixed_step_in_which_the_clock_passes_the_marker() {
    // The play in onStart runs the clock in the first step, so step 16 passes 15/60 to 16/60.
    let mut app = start(&["Striker"], json!({ "contact": 0.26 }));
    app.step_frames(15, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), Vec::<Value>::new());
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![json!({
            "name": "contact", "clip": "Punch", "clipFile": MODEL, "layer": null,
            "time": 0.26, "weight": 1, "step": 16,
        })]
    );
    app.step_frames(20, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app).len(), 1, "the clip does not loop");
}

#[test]
fn a_play_in_a_callback_starts_in_the_next_step_and_a_callback_cannot_move_a_character() {
    let mut app = start_fighter(
        &["Combo"],
        json!({ "contact": 0.26 }),
        json!({ "character_body": {}, "collider3d": {} }),
    );
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![json!({ "error": "CharacterBody3D.moveAndSlide works only in onFixedUpdate." })]
    );
    let state = body_state(&app);
    assert_eq!((state.clip.as_deref(), state.time), (Some("Idle"), 0.0));
    app.step_frames(1, DT);
    assert_eq!(body_state(&app).time, DT);
}

#[test]
fn a_second_on_marker_call_of_a_component_replaces_its_callback() {
    let mut app = start(&["Replacer"], json!({ "contact": 0.26 }));
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![json!({ "callback": "step", "step": 16 })]
    );
}
