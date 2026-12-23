//! Scripts play and stop gamepad pulses, and read the status of the vibration.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name, PauseReason, Time};
use phi_engine::LoadedProject;
use phi_input::{
    InputState, LoggedPulse, MotorLevels, Vibration, VibrationStatus, VibrationStrength,
};
use phi_script::{ScriptChanges, ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

/// The fixed time step, so that each frame has exactly one fixed step.
const DT: f32 = 1.0 / 60.0;

/// A scene with one entity that has the script `component` with `props`.
fn scene(component: &str, props: &Value) -> String {
    json!({
        "version": 23,
        "entities": [{
            "name": "Vibration",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    })
    .to_string()
}

/// The game with one entity that has the script `component`, before its first frame.
fn start(component: &str) -> App {
    start_scenes(&[("scenes/main.scn", scene(component, &json!({})))])
}

/// The game with these scenes, before its first frame. The first is the entry scene.
fn start_scenes(scenes: &[(&str, String)]) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_vibration/scripts/index.ts");
    let manifest = format!(
        "[project]\nname = 'Script vibration'\nentry_scene = '{}'\n\
         [input.actions]\nbuzz = [{{ device = 'key', code = 'Space' }}]\n",
        scenes[0].0
    );
    let scenes = scenes
        .iter()
        .map(|(path, scene)| ((*path).to_owned(), scene.clone()))
        .collect();
    let mut app = LoadedProject::from_sources(
        &manifest,
        scenes,
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.startup();
    app
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

fn log(app: &App) -> Vec<LoggedPulse> {
    let vibration = app.world.get_resource::<Vibration>().unwrap();
    vibration.log().iter().copied().collect()
}

fn step(app: &App) -> u64 {
    app.world.get_resource::<InputState>().unwrap().step()
}

#[test]
fn a_pulse_of_a_script_is_in_the_log_with_its_step_and_the_level_for_both_motors() {
    let mut app = start("PulseOnce");
    let mut pulse_step = None;
    for _ in 0..10 {
        app.tick(DT);
        if pulse_step.is_none() && !log(&app).is_empty() {
            pulse_step = Some(step(&app));
        }
    }

    assert_eq!(script_error(&app), None);
    assert_eq!(
        pulse_step,
        Some(3),
        "PulseOnce plays in the third fixed step"
    );
    assert_eq!(
        log(&app),
        [LoggedPulse {
            step: pulse_step.unwrap(),
            low: 0.5,
            high: 0.5,
            seconds: 0.1,
            status: VibrationStatus::NoGamepad,
        }]
    );
}

fn vibration(app: &mut App) -> &mut Vibration {
    app.world.get_resource_mut::<Vibration>().unwrap()
}

/// The names of the entities in the world.
fn names(app: &App) -> Vec<String> {
    app.world
        .entities()
        .into_iter()
        .filter_map(|entity| app.world.get_component::<Name>(entity))
        .map(|name| name.0.clone())
        .collect()
}

/// The value that a script reported in the name of an entity, after `label`.
fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let json = names(app)
        .into_iter()
        .find_map(|name| name.strip_prefix(&prefix).map(str::to_owned))
        .unwrap_or_else(|| panic!("no report {label} in {:?}", names(app)));
    serde_json::from_str(&json).unwrap()
}

#[test]
fn a_script_reads_the_status_of_the_vibration_from_the_start_of_its_step() {
    let mut app = start("ReadStatus");
    app.step_frames(2, DT);
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(3, DT);
    vibration(&mut app).set_strength(VibrationStrength::new(0.0).unwrap());
    app.step_frames(4, DT);

    assert_eq!(script_error(&app), None);
    assert_eq!(
        report(&app, "statuses"),
        json!(["no-gamepad", "ready", "off"])
    );
}

fn motors(app: &App) -> MotorLevels {
    app.world.get_resource::<Vibration>().unwrap().motors()
}

#[test]
fn a_stop_of_a_script_ends_its_pulses() {
    let mut app = start("StopLater");
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(3, DT);
    assert_eq!(motors(&app), MotorLevels::new(0.6, 0.2).unwrap());

    app.tick(DT);

    assert_eq!(script_error(&app), None);
    assert_eq!(motors(&app), MotorLevels::ZERO);
}

#[test]
fn each_wrong_value_of_a_pulse_gives_its_error_at_the_call_with_a_correct_example() {
    let mut app = start("PulseMessages");
    app.tick(DT);

    let strength = "{ strength: 0.5, seconds: 0.2 }";
    let levels = "{ low: 0.8, high: 0.2, seconds: 0.2 }";
    let seconds = |example: &str, got: &str| {
        format!(
            "RangeError: Input.vibrate() needs more than 0 and at most 5 seconds, such as \
             {example}. It got {got}."
        )
    };
    let level = |kind: &str, example: &str, got: &str| {
        format!(
            "RangeError: Input.vibrate() needs {kind} from 0 to 1, such as {example}. It got {got}."
        )
    };
    assert_eq!(script_error(&app), None);
    assert_eq!(
        report(&app, "messages"),
        json!([
            format!("TypeError: Input.vibrate() needs a pulse, such as {strength}. It got null."),
            level("a strength", strength, "1.5"),
            seconds(strength, "9"),
            seconds(strength, "0"),
            level("a strength", strength, "NaN"),
            level("a strength", strength, "undefined"),
            seconds(strength, "undefined"),
            level("a low level", levels, "-0.1"),
            level("a high level", levels, "2"),
            seconds(levels, "Infinity"),
            format!(
                "TypeError: Input.vibrate() needs one strength or a low and a high level, not \
                 both, such as {strength} or {levels}."
            ),
            seconds(strength, "1e-60"),
        ])
    );
    assert_eq!(log(&app), []);
}

#[test]
fn a_failed_step_drops_its_pulses() {
    let mut app = start("FailedPulse");
    app.step_frames(5, DT);

    let error = script_error(&app).expect("the step of the first pulse fails");
    assert!(error.contains("This step fails"), "{error}");
    let levels: Vec<f32> = log(&app).iter().map(|pulse| pulse.low).collect();
    assert_eq!(levels, [0.7]);
}

#[test]
fn a_scene_change_stops_the_pulses_also_of_on_destroy() {
    let mut app = start_scenes(&[
        (
            "scenes/main.scn",
            scene("SceneChange", &json!({ "next": "scenes/next.scn" })),
        ),
        ("scenes/next.scn", scene("ReadStatus", &json!({}))),
    ]);
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(2, DT);
    assert_ne!(motors(&app), MotorLevels::ZERO);

    app.step_frames(3, DT);

    assert_eq!(script_error(&app), None);
    let levels: Vec<f32> = log(&app).iter().map(|pulse| pulse.low).collect();
    assert_eq!(levels, [0.5, 0.3], "onDestroy played its pulse");
    assert_eq!(motors(&app), MotorLevels::ZERO);
}

#[test]
fn a_reload_of_the_scripts_stops_the_old_pulses_and_keeps_the_log() {
    let mut app = start("StopLater");
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(2, DT);
    assert_ne!(motors(&app), MotorLevels::ZERO);

    app.world.resource_or_default::<ScriptChanges>().record();
    app.tick(DT);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.reload_count, 2);
    // The new scripts start again and play their first pulse, with no pulse of the old scripts.
    assert_eq!(motors(&app), MotorLevels::new(0.6, 0.2).unwrap());
    assert_eq!(log(&app).len(), 2);
}

/// Plays the presses of `buzz` in these fixed steps, and gives the log.
fn replay(presses: &[u32]) -> Vec<LoggedPulse> {
    let mut app = start("PulseOnPress");
    for frame in 1..=30 {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action("buzz", presses.contains(&frame));
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);
    log(&app)
}

#[test]
fn the_same_replay_gives_the_same_log_two_times() {
    let presses = [4, 5, 12, 20];
    let first = replay(&presses);

    assert_eq!(first.len(), 3, "{first:?}");
    assert_eq!(replay(&presses), first);
}

#[test]
fn a_pulse_in_on_start_of_the_new_scene_plays_after_a_scene_change() {
    let mut app = start_scenes(&[
        (
            "scenes/main.scn",
            scene("SceneChange", &json!({ "next": "scenes/next.scn" })),
        ),
        ("scenes/next.scn", scene("PulseOnStart", &json!({}))),
    ]);
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(6, DT);

    assert_eq!(script_error(&app), None);
    let levels: Vec<f32> = log(&app).iter().map(|pulse| pulse.low).collect();
    assert_eq!(levels, [0.5, 0.3, 0.4]);
    assert_eq!(motors(&app), MotorLevels::new(0.4, 0.4).unwrap());
}

#[test]
fn a_scene_change_stops_the_pulses_also_when_on_destroy_throws() {
    let mut app = start_scenes(&[
        (
            "scenes/main.scn",
            scene("ThrowingDestroy", &json!({ "next": "scenes/next.scn" })),
        ),
        ("scenes/next.scn", scene("ReadStatus", &json!({}))),
    ]);
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(2, DT);
    assert_ne!(motors(&app), MotorLevels::ZERO);

    app.step_frames(12, DT);

    // A throw in onDestroy() goes to the log and does not stop the scripts.
    assert_eq!(script_error(&app), None);
    assert_eq!(motors(&app), MotorLevels::ZERO);
    assert_eq!(
        report(&app, "statuses"),
        json!(["ready"]),
        "the next scene runs"
    );
}

#[test]
fn a_script_that_runs_when_paused_plays_a_pulse_in_a_paused_game() {
    let mut app = start("PausedPulse");
    vibration(&mut app).set_pad(VibrationStatus::Ready);
    app.step_frames(5, DT);

    assert_eq!(script_error(&app), None);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.paused, Some(PauseReason::Game));
    assert_eq!(motors(&app), MotorLevels::new(0.6, 0.6).unwrap());
}
