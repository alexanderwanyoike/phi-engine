//! Scripts play and stop gamepad pulses, and read the status of the vibration.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Name};
use phi_engine::LoadedProject;
use phi_input::{
    InputState, LoggedPulse, MotorLevels, Vibration, VibrationStatus, VibrationStrength,
};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

/// The fixed time step, so that each frame has exactly one fixed step.
const DT: f32 = 1.0 / 60.0;

/// A scene with one entity that has the script `component` with `props`.
fn scene(component: &str, props: &Value) -> String {
    json!({
        "version": 22,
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
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_vibration/scripts/index.ts");
    let manifest = "[project]\nname = 'Script vibration'\nentry_scene = 'scenes/main.scn'\n";
    let scenes = BTreeMap::from([("scenes/main.scn".to_owned(), scene(component, &json!({})))]);
    let mut app = LoadedProject::from_sources(
        manifest,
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
        ])
    );
    assert_eq!(log(&app), []);
}
