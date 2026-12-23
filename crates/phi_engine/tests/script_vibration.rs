//! Scripts play and stop gamepad pulses, and read the status of the vibration.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;
use phi_input::{InputState, LoggedPulse, Vibration, VibrationStatus};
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
    let scenes = BTreeMap::from([(
        "scenes/main.scn".to_owned(),
        scene(component, &json!({})),
    )]);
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
