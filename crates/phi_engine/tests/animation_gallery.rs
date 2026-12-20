//! The animation gallery example fires its markers headless, in a 3D scene and in a side view.

use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_engine::core::App;
use phi_engine::scene::MarkerEvents;
use phi_engine::{LoadedProject, ReplayInput};
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

const SCENES: [&str; 2] = ["scenes/gallery-3d.scn", "scenes/gallery-side.scn"];
const MODEL: &str = "assets/models/block-character.glb";
const WIDTH: u32 = 640;
const HEIGHT: u32 = 360;
/// Three seconds: the walk passes six steps and the punch passes its contact more than once.
const STEPS: usize = 180;

/// One marker event of one fixed step, with no entity, so two scenes can give equal events.
#[derive(Debug, PartialEq)]
struct Passed {
    step: usize,
    name: String,
    clip: String,
    layer: Option<String>,
    time: f32,
    weight: f32,
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/animation_gallery")
}

fn start(scene: &str) -> App {
    let project = LoadedProject::load(folder());
    assert!(
        project.is_ok(),
        "the example does not load: {:?}",
        project.as_ref().err()
    );
    let mut project = project.unwrap();
    project.manifest.project.entry_scene = scene.to_owned();
    let mut app = project.build_app(true).expect("the app builds");
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app.startup();
    app
}

fn assert_no_script_error(app: &App, scene: &str) {
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None, "{scene}");
}

/// Steps the scene one fixed step at a time and gives the marker events of each step.
fn passed_markers(app: &mut App, scene: &str) -> Vec<Passed> {
    let mut passed = Vec::new();
    for step in 1..=STEPS {
        ReplayInput::default().step_fixed(app).unwrap();
        let events = app.world.get_resource::<MarkerEvents>().unwrap();
        passed.extend(events.0.iter().map(|event| Passed {
            step,
            name: event.name.to_string(),
            clip: event.clip.clone(),
            layer: event.layer.clone(),
            time: event.time,
            weight: event.weight,
        }));
    }
    assert_no_script_error(app, scene);
    passed
}

#[test]
fn the_side_view_fires_the_same_markers_in_the_same_steps_as_the_3d_scene() {
    let [three_d, side] = SCENES.map(|scene| {
        let mut app = start(scene);
        let passed = passed_markers(&mut app, scene);
        let played = app.world.get_resource::<AudioStats>().unwrap().total_played;
        (passed, played)
    });
    assert_eq!(side, three_d);
    let (passed, played) = three_d;
    let steps = passed
        .iter()
        .filter(|event| event.name == "step" && event.layer.is_none())
        .count();
    let contacts = passed
        .iter()
        .filter(|event| event.name == "contact" && event.layer.as_deref() == Some("upperBody"))
        .count();
    assert!(steps >= 4, "{passed:?}");
    assert!(contacts >= 2, "{passed:?}");
    let strong = passed
        .iter()
        .filter(|event| event.name == "step" && event.weight >= 0.5)
        .count();
    assert_eq!(played, strong as u64, "one step sound for each strong step");
}

#[test]
fn the_committed_model_is_the_block_character_of_the_fixture() {
    let committed = std::fs::read(folder().join(MODEL)).expect("the example commits its model");
    assert!(
        committed == block_character::block_character(),
        "Run `cargo run -p phi_scene --example block_character_fixture -- examples/animation_gallery/{MODEL}`."
    );
}
