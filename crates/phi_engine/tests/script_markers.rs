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
use phi_scene::{
    animator_state, apply_scene_command, AnimatorState, SceneCommand, SetAnimationMarkersArgs,
};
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
    start_scene(components, markers, fields, &[])
}

/// As `start`, with a second entity named Watcher that has the `watcher` components.
fn start_with_watcher(components: &[&str], markers: Value, watcher: &[&str]) -> App {
    start_scene(components, markers, json!({}), watcher)
}

fn attachments(components: &[&str]) -> Vec<Value> {
    components
        .iter()
        .map(|component| json!({ "component": component, "props": {} }))
        .collect()
}

fn start_scene(components: &[&str], markers: Value, fields: Value, watcher: &[&str]) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_markers/scripts/index.ts");
    let mut fighter = json!({
        "name": "Fighter",
        "transform3d": { "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "scripts": attachments(components),
        "children": [{
            "name": "Body",
            "model": MODEL,
            "animator": { "markers": { "Punch": markers } },
        }],
    });
    for (key, value) in fields.as_object().unwrap() {
        fighter[key] = value.clone();
    }
    let mut entities = vec![fighter];
    if !watcher.is_empty() {
        entities.push(json!({ "name": "Watcher", "scripts": attachments(watcher) }));
    }
    let scene = json!({ "version": 23, "entities": entities });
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

fn body(app: &App) -> u64 {
    let (body, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Body")
        .unwrap();
    body.to_u64()
}

fn body_state(app: &App) -> AnimatorState {
    animator_state(&app.world, body(app)).unwrap()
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
fn a_frame_of_three_fixed_steps_gives_each_callback_in_its_own_step() {
    // Steps 16, 17 and 18 pass 15/60 to 18/60, one contact in each.
    let mut app = start(&["Striker"], json!({ "contact": [0.26, 0.275, 0.29] }));
    app.step_frames(15, DT);
    app.step_frames(1, 3.0 * DT);
    assert_eq!(script_error(&app), None);
    let steps: Vec<Value> = reports(&app)
        .into_iter()
        .map(|report| report["step"].clone())
        .collect();
    assert_eq!(steps, [16, 17, 18]);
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

#[test]
fn a_destroyed_component_loses_its_callback() {
    let mut app = start_with_watcher(
        &["Striker"],
        json!({ "contact": 0.26 }),
        &["Watcher", "Leaver"],
    );
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app).len(), 1, "{:?}", reports(&app));
    assert_eq!(reports(&app)[0]["name"], "contact");
}

#[test]
fn a_callback_whose_owner_a_callback_destroyed_does_not_run() {
    let mut app = start_with_watcher(&["Killer"], json!({ "contact": 0.26 }), &["Watcher"]);
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "killer": "contact" })]);
}

#[test]
fn a_callback_whose_owner_waits_for_a_deferred_destroy_does_not_run() {
    let mut app = start_with_watcher(
        &["DeferredKiller"],
        json!({ "contact": 0.26 }),
        &["Watcher"],
    );
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "killer": "contact" })]);
}

#[test]
fn a_callback_that_a_callback_adds_waits_for_the_next_step() {
    let mut app = start(&["Chainer"], json!({ "contact": 0.26, "hit": 0.26 }));
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "contact": 16 })]);
    app.step_frames(60, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![
            json!({ "contact": 16 }),
            json!({ "contact": 76 }),
            json!({ "hit": 76 })
        ]
    );
}

#[test]
fn a_destroyed_animator_fires_no_more_callbacks_in_the_step() {
    let mut app = start(&["Breaker"], json!({ "contact": 0.26, "hit": 0.26 }));
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "breaker": "contact" })]);
}

#[test]
fn an_animator_that_waits_for_a_deferred_destroy_fires_no_more_callbacks_in_the_step() {
    let mut app = start(
        &["DeferredBreaker"],
        json!({ "contact": 0.26, "hit": 0.26 }),
    );
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "breaker": "contact" })]);
}

#[test]
fn the_child_animator_of_a_root_that_waits_for_a_deferred_destroy_fires_no_more_callbacks() {
    let mut app = start_with_watcher(
        &["RootBreaker"],
        json!({ "contact": 0.255, "hit": 0.26 }),
        &["HitWatcher"],
    );
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "breaker": "contact" })]);
}

#[test]
fn a_wrong_on_marker_call_gives_an_error_that_names_the_problem() {
    let mut app = start(&["Mistakes"], json!({ "contact": 0.26, "hit": 0.5 }));
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![
            json!({
                "empty": "Animator.onMarker needs a marker name, such as 'contact'.",
                "near": format!("The Animator of {MODEL} has no marker 'contakt'. Did you mean 'contact'?"),
                "far": format!("The Animator of {MODEL} has no marker 'block'. It has contact, hit."),
            }),
            json!({ "dead": "Animator.onMarker needs a live model entity." }),
        ]
    );
}

#[test]
fn a_script_can_listen_for_a_marker_that_an_agent_added() {
    let mut app = start(&["LateListener"], json!({ "contact": 0.26 }));
    app.step_frames(1, DT);
    let markers = serde_json::from_value(json!({ "block": 0.5 })).unwrap();
    let id = body(&app);
    apply_scene_command(
        &mut app.world,
        SceneCommand::SetAnimationMarkers(SetAnimationMarkersArgs {
            id,
            clip: "Punch".to_owned(),
            from: None,
            markers,
        }),
    )
    .unwrap();
    // The play in the second step runs the clock from that step, so step 32 passes 0.5.
    app.step_frames(31, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app), vec![json!({ "block": 0.5 })]);
}

#[test]
fn a_layer_marker_gives_the_layer_name_and_its_weight() {
    let mut app = start(&["LayeredStriker"], json!({ "contact": 0.26 }));
    app.step_frames(16, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(
        reports(&app),
        vec![json!({ "layer": "upper", "weight": 1 })]
    );
}
