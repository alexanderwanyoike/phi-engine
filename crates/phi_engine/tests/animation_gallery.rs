//! The animation gallery example fires its markers headless, in a 3D scene and in a side view.

use std::path::{Path, PathBuf};

use phi_audio::AudioStats;
use phi_engine::core::App;
use phi_engine::render::{with_frame, HeadlessRenderer, RenderLevel};
use phi_engine::render_cpu::CpuRenderer;
use phi_engine::scene::MarkerEvents;
use phi_engine::{LoadedProject, ReplayInput};
use phi_input::{InputState, KeyCode};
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
fn the_first_strong_step_plays_the_step_sound_in_its_step() {
    for scene in SCENES {
        let mut app = start(scene);
        let first_step = (0..STEPS).find(|_| {
            ReplayInput::default().step_fixed(&mut app).unwrap();
            let events = app.world.get_resource::<MarkerEvents>().unwrap();
            events
                .0
                .iter()
                .any(|event| event.name.as_ref() == "step" && event.weight >= 0.5)
        });
        assert!(first_step.is_some(), "{scene}: no strong step");
        let played = app.world.get_resource::<AudioStats>().unwrap().total_played;
        assert_eq!(played, 1, "{scene}");
    }
}

#[test]
fn the_committed_model_is_the_block_character_of_the_fixture() {
    let committed = std::fs::read(folder().join(MODEL)).expect("the example commits its model");
    assert!(
        committed == block_character::block_character(),
        "Run `cargo run -p phi_scene --example block_character_fixture -- examples/animation_gallery/{MODEL}`."
    );
}

/// Steps the scene until the fist passes the contact marker, then two steps more, so the sparks
/// fly and the flash is on.
fn step_past_a_contact(app: &mut App, scene: &str) {
    for _ in 0..STEPS {
        ReplayInput::default().step_fixed(app).unwrap();
        let events = app.world.get_resource::<MarkerEvents>().unwrap();
        if events
            .0
            .iter()
            .any(|event| event.name.as_ref() == "contact")
        {
            for _ in 0..2 {
                ReplayInput::default().step_fixed(app).unwrap();
            }
            assert_no_script_error(app, scene);
            return;
        }
    }
    panic!("{scene}: the fist passes no contact marker");
}

fn render(app: &mut App, level: RenderLevel) -> Vec<u8> {
    with_frame(&mut app.world, |frame, fonts| {
        if level == RenderLevel::Basic {
            let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).expect("Basic renderer");
            renderer.render(frame, fonts).expect("Basic picture");
            return renderer.rgba().to_vec();
        }
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level))
            .expect("headless renderer");
        renderer.render_to_rgba8(frame, fonts).expect("GPU picture")
    })
}

/// The pixels as bright as the hot sparks and the flash. The pale head of the fighter has some
/// too, so a picture with no contact gives the base count.
fn hot_pixels(rgba: &[u8]) -> usize {
    rgba.chunks_exact(4)
        .filter(|pixel| pixel[0] > 235 && pixel[1] > 200)
        .count()
}

/// The fewest more hot pixels in a contact picture than in a picture before the first contact.
/// The captures show at least 1222 more.
const MIN_SPARK_PIXELS: usize = 600;

#[test]
fn each_gallery_scene_shows_the_sparks_of_a_contact_on_each_level() {
    let levels = [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic];
    let mut failures = Vec::new();
    for scene in SCENES {
        let mut app = start(scene);
        ReplayInput::default().step_fixed(&mut app).unwrap();
        let calm = levels.map(|level| hot_pixels(&render(&mut app, level)));
        step_past_a_contact(&mut app, scene);
        for (level, calm) in levels.into_iter().zip(calm) {
            let rgba = render(&mut app, level);
            let name = format!(
                "{}-{level:?}",
                scene.trim_start_matches("scenes/").trim_end_matches(".scn")
            );
            if let Ok(folder) = std::env::var("PHI_SCREENSHOT_DIR") {
                image::RgbaImage::from_raw(WIDTH, HEIGHT, rgba.clone())
                    .unwrap()
                    .save(Path::new(&folder).join(format!("{name}.png")))
                    .unwrap();
            }
            let hit = hot_pixels(&rgba);
            if hit < calm + MIN_SPARK_PIXELS {
                failures.push(format!(
                    "{name}: {calm} hot pixels before the contact, {hit} after it"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Presses Space for one frame, then runs the new scene for half a second.
fn press_space(app: &mut App) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_key(KeyCode::Space, held);
        app.step_frames(1, 1.0 / 60.0);
    }
    app.step_frames(30, 1.0 / 60.0);
    assert_no_script_error(app, "after Space");
}

/// The camera position of the scene on screen. The two gallery scenes have different cameras.
fn camera_position(app: &App) -> glam::Vec3 {
    app.world
        .get_resource::<phi_engine::render::FrameDesc>()
        .unwrap()
        .camera_3d
        .position
}

#[test]
fn space_switches_between_the_3d_and_the_side_view() {
    let mut app = start(SCENES[0]);
    // The first frame starts the preload of the step sound. A press during the loading hold is
    // dropped, as in any pause, so the test completes the load first.
    app.step_frames(1, 1.0 / 60.0);
    phi_engine::asset::complete_held_loads(&mut app.world).unwrap();
    let three_d = camera_position(&app);
    press_space(&mut app);
    let side = camera_position(&app);
    assert_ne!(side, three_d, "Space does not change to the side view");
    press_space(&mut app);
    assert_eq!(
        camera_position(&app),
        three_d,
        "Space does not change back to 3D"
    );
}
