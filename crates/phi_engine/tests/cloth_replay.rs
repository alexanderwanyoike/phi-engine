//! The cloth scene of the browser tests: a character with two tails that touch each other and the
//! torso runs, runs back, turns and jumps. The desktop gives the recording that
//! `tests/web/physicsParentReplay.spec.ts` compares with Chromium, and the captures of the PR.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;
mod level_render;
#[path = "support/recording.rs"]
mod recording;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Once, OnceLock};

use phi_asset::{AssetServer, DirReader};
use phi_core::{App, Entity, Name, Stage, Vec3, World};
use phi_engine::render::RenderLevel;
use phi_engine::{check_names_file, GameState, LoadedProject, NamesFileState, ReplayInput};
use phi_scene::{world_transform_3d, ClothBody};
use phi_script::{ScriptRuntime, ScriptSource};
use recording::assert_recording;
use serde_json::{json, Value};

/// One round of the `Runner` script.
const STEPS: usize = 360;
/// The recording keeps the state at the end of each part of the round, so it stays small.
const EACH: usize = 30;
/// Half of the shortest edge of a tail, as `phi_physics` makes it.
const PARTICLE_RADIUS: f32 = 0.0125;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/cloth")
}

/// The model is made in code, as `scripts/build-cloth-test.sh` makes it for the browser test.
/// A runner with one process for each test writes it in each process, so each process writes its
/// own file one time and renames it, and a test that reads it never sees a part of a file.
fn write_model() {
    static WRITTEN: Once = Once::new();
    WRITTEN.call_once(write_model_file);
}

fn write_model_file() {
    let models = fixture().join("assets/models");
    std::fs::create_dir_all(&models).unwrap();
    let part = models.join(format!("cloth.glb.{}.part", std::process::id()));
    std::fs::write(&part, cloth_character::cloth_character()).unwrap();
    std::fs::rename(&part, models.join("cloth.glb")).unwrap();
}

/// The rig of the model `Body` below the runner of `scene`.
fn rig(scene: &mut Value) -> &mut Value {
    let entities = scene["entities"].as_array_mut().unwrap();
    let runner = entities
        .iter_mut()
        .find(|entity| entity["name"] == "Runner");
    let body = &mut runner.unwrap()["children"][0];
    assert_eq!(body["name"], "Body");
    &mut body["physics_rig"]
}

/// The radius and the half length of the straight part of the torso capsule of the rig.
fn torso_capsule(scene: &mut Value) -> (f32, f32) {
    let capsule = &rig(scene)["parts"][0]["shape"]["capsule"];
    let [radius, height] =
        ["radius", "height"].map(|field| capsule[field].as_f64().unwrap() as f32);
    (radius, height / 2.0 - radius)
}

fn scene() -> Value {
    let text = std::fs::read_to_string(fixture().join("scenes/main.scn")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// The game of the fixture with `scene` as its entry scene.
fn game(scene: &Value) -> App {
    let folder = fixture();
    write_model();
    let manifest = std::fs::read_to_string(folder.join("phi.toml")).unwrap();
    LoadedProject::from_sources(
        &manifest,
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(folder.join("scripts/index.ts")),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(DirReader::new(&folder).unwrap()))
    .unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found.map(|(entity, _)| entity).unwrap()
}

fn assert_no_script_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// The distance of `point` from the segment from `start` to `end`.
fn segment_distance(point: Vec3, start: Vec3, end: Vec3) -> f32 {
    let along = end - start;
    let part = ((point - start).dot(along) / along.length_squared()).clamp(0.0, 1.0);
    point.distance(start + along * part)
}

/// The smallest distance between the particles of the two tails, and the depth of the deepest
/// particle centre inside the torso capsule (below 0 when all are outside), after a step.
fn contacts(world: &World, (radius, half_length): (f32, f32)) -> (f32, f32) {
    let body = world
        .get_component::<ClothBody>(named(world, "Body"))
        .unwrap();
    let [tail_a, tail_b] = [0, 1].map(|index| &body.pieces[index].positions);
    let closest = tail_a
        .iter()
        .flat_map(|a| tail_b.iter().map(move |b| a.distance(*b)))
        .fold(f32::INFINITY, f32::min);
    let torso = world_transform_3d(world, named(world, "Torso")).unwrap().0;
    let [start, end] = [-half_length, half_length]
        .map(|y| Vec3::from(torso.transform_point3a((Vec3::Y * y).into())));
    let deepest = tail_a
        .iter()
        .chain(tail_b)
        .map(|&particle| radius - segment_distance(particle, start, end))
        .fold(f32::NEG_INFINITY, f32::max);
    (closest, deepest)
}

struct Run {
    states: Vec<GameState>,
    closest: f32,
    deepest: f32,
    /// The highest place of the runner.
    highest: f32,
}

/// The tests share one run with `cargo test`, so the scene plays only once.
fn played() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(play)
}

fn play() -> Run {
    let mut scene = scene();
    let torso = torso_capsule(&mut scene);
    let mut app = game(&scene);
    // The game comes from the sources, which do not write the names file, so a stale committed
    // file fails here.
    assert_eq!(
        check_names_file(&fixture()).unwrap().state,
        NamesFileState::Current,
        "Run `phi types tests/web/fixtures/cloth` and commit the file."
    );
    app.startup();
    let mut run = Run {
        states: Vec::new(),
        closest: f32::INFINITY,
        deepest: f32::NEG_INFINITY,
        highest: f32::NEG_INFINITY,
    };
    let runner = named(&app.world, "Runner");
    for step in 1..=STEPS {
        ReplayInput::default().step_fixed(&mut app).unwrap();
        let (closest, deepest) = contacts(&app.world, torso);
        run.closest = run.closest.min(closest);
        run.deepest = run.deepest.max(deepest);
        let place = world_transform_3d(&app.world, runner)
            .unwrap()
            .0
            .translation;
        run.highest = run.highest.max(place.y);
        if step % EACH == 0 {
            run.states.push(GameState::of(&app.world));
        }
    }
    assert_no_script_error(&app);
    run
}

#[test]
fn the_tails_touch_each_other_and_go_through_nothing() {
    let run = played();
    for state in &run.states {
        assert!(state.duplicates.is_empty(), "{:?}", state.duplicates);
    }
    let runner: Vec<[f32; 3]> = run
        .states
        .iter()
        .map(|state| state.positions["Runner"])
        .collect();
    assert!(runner[2][2] > 2.0, "no run forward: {:?}", runner[2]);
    assert!(runner[5][2].abs() < 0.01, "no run back: {:?}", runner[5]);
    // A jump at 6 m/s with a gravity of 24 m/s² goes 0.75 m up.
    let jump = run.highest - runner[0][1];
    assert!(jump > 0.6, "the jump goes {jump} m up");
    assert!(
        run.closest > PARTICLE_RADIUS,
        "the tails go through each other: {} m",
        run.closest
    );
    assert!(
        run.closest < 2.0 * PARTICLE_RADIUS + 0.005,
        "the tails do not touch: {} m",
        run.closest
    );
    assert!(
        run.deepest < PARTICLE_RADIUS / 2.0,
        "a particle centre is {} m inside the torso",
        run.deepest
    );
    assert!(
        run.deepest > -0.01,
        "the tails do not touch the torso: {} m",
        run.deepest
    );
}

#[test]
fn the_desktop_gives_the_committed_recording_of_the_browser_test() {
    let path = fixture().join("recording.jsonl");
    assert_recording(&path, "PHI_RECORD_CLOTH", &played().states);
}

#[derive(Default)]
struct StepStates(Vec<GameState>);

#[test]
fn frame_times_of_1_30_1_60_and_1_144_give_the_same_bones_after_each_fixed_step() {
    let seconds = STEPS as u32 / 60;
    let runs: Vec<Vec<GameState>> = [30, 60, 144]
        .into_iter()
        .map(|rate| {
            let mut app = game(&scene());
            app.world.insert_resource(StepStates::default());
            app.add_system(Stage::FixedPostUpdate, |world: &mut World| {
                let state = GameState::of(world);
                world
                    .get_resource_mut::<StepStates>()
                    .unwrap()
                    .0
                    .push(state);
            });
            app.step_frames(seconds * rate, 1.0 / rate as f32);
            assert_no_script_error(&app);
            app.world.remove_resource::<StepStates>().unwrap().0
        })
        .collect();
    // A sum of frame times can end just below or above the last step of the round.
    let steps = runs.iter().map(Vec::len).min().unwrap();
    assert!(steps >= STEPS - 1, "{steps} fixed steps");
    let steps = runs[0].iter().zip(&runs[1]).zip(&runs[2]).enumerate();
    for (step, ((at_30, at_60), at_144)) in steps {
        assert!(at_30 == at_60, "1/30 and 1/60 differ after step {step}");
        assert!(at_60 == at_144, "1/60 and 1/144 differ after step {step}");
    }
    let replayed = played().states.iter();
    let framed = runs[1].iter().skip(EACH - 1).step_by(EACH);
    for (index, (replayed, framed)) in replayed.zip(framed).enumerate() {
        let step = (index + 1) * EACH;
        assert!(
            replayed == framed,
            "the frames and the replay differ after step {step}"
        );
    }
}

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;
/// In the turn, the tails swing into each other and lie on the torso.
const CAPTURE_STEP: usize = 220;

fn sky(zenith: [f32; 3], horizon: [f32; 3], glow: [f32; 3]) -> Value {
    let colour = |[r, g, b]: [f32; 3]| json!({ "r": r, "g": g, "b": b, "a": 1 });
    json!({
        "sky_zenith": colour(zenith),
        "sky_horizon": colour(horizon),
        "sky_horizon_glow": colour(glow)
    })
}

/// The pixels of the red tails.
fn tail_pixels(picture: &[u8]) -> usize {
    picture
        .chunks_exact(4)
        .filter(|pixel| u16::from(pixel[0]) > u16::from(pixel[1]) + 40)
        .count()
}

fn differing_pixels(first: &[u8], second: &[u8]) -> usize {
    first
        .chunks_exact(4)
        .zip(second.chunks_exact(4))
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24))
        .count()
}

/// The picture of the gameplay camera at `CAPTURE_STEP`.
fn capture(scene: &Value) -> Vec<u8> {
    let mut app = game(scene);
    app.startup();
    for _ in 0..CAPTURE_STEP {
        ReplayInput::default().step_fixed(&mut app).unwrap();
    }
    assert_no_script_error(&app);
    level_render::render(&mut app, RenderLevel::Full, WIDTH, HEIGHT)
}

#[test]
fn the_gameplay_camera_shows_the_tails_with_and_without_cloth_on_a_dark_and_a_bright_sky() {
    let skies = [
        (
            "dark",
            sky([0.01, 0.012, 0.02], [0.03, 0.03, 0.045], [0.04, 0.03, 0.04]),
        ),
        (
            "bright",
            sky([0.3, 0.5, 0.85], [0.65, 0.75, 0.9], [0.75, 0.75, 0.75]),
        ),
    ];
    for (name, environment) in skies {
        let [with_cloth, without_cloth] = [true, false].map(|cloth| {
            let mut scene = scene();
            scene["environment"] = environment.clone();
            if !cloth {
                rig(&mut scene)
                    .as_object_mut()
                    .unwrap()
                    .remove("cloth")
                    .unwrap();
            }
            let picture = capture(&scene);
            if let Some(dir) = std::env::var_os("PHI_CLOTH_CAPTURE_DIR") {
                let cloth = if cloth { "with" } else { "without" };
                let image = image::RgbaImage::from_raw(WIDTH, HEIGHT, picture.clone()).unwrap();
                let file = format!("cloth-scene-{name}-{cloth}-cloth.png");
                image.save(Path::new(&dir).join(file)).unwrap();
            }
            picture
        });
        for picture in [&with_cloth, &without_cloth] {
            let tails = tail_pixels(picture);
            assert!(tails > 500, "{tails} pixels of the tails on the {name} sky");
        }
        let changed = differing_pixels(&with_cloth, &without_cloth);
        assert!(
            changed > 500,
            "the cloth moves {changed} pixels on the {name} sky"
        );
    }
}
