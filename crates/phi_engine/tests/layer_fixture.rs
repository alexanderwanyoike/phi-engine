//! The animation layer fixture of the browser tests. A block character aims while it walks.
//! Each render level must draw the layer pose like one clip with the same pose.

use std::path::{Path, PathBuf};
use std::sync::Once;

use phi_animation::write_poses;
use phi_core::{App, Name};
use phi_engine::render::{with_current_frame, HeadlessRenderer, RenderLevel};
use phi_engine::{check_names_file, LoadedProject, NamesFileState};
use phi_render_cpu::CpuRenderer;
use phi_scene::{
    apply_scene_command, Animator, PlayAnimationArgs, SceneCommand, StopAnimationArgs,
};
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/layers")
}

/// The model is made in code, as `scripts/build-layers-test.sh` makes it for the browser test.
/// The tests of this file run at the same time, so only the first one writes it. A runner with
/// one process for each test writes it in each process, so each process writes its own file
/// and renames it, and a test that reads it never sees a part of a file.
fn start() -> App {
    static MODEL: Once = Once::new();
    let folder = fixture();
    MODEL.call_once(|| {
        let models = folder.join("assets/models");
        std::fs::create_dir_all(&models).unwrap();
        let part = models.join(format!("block.glb.{}.part", std::process::id()));
        std::fs::write(&part, block_character::block_character()).unwrap();
        std::fs::rename(&part, models.join("block.glb")).unwrap();
    });
    // The project load writes a stale names file, so a model change must fail here instead.
    assert_eq!(
        check_names_file(&folder).unwrap().state,
        NamesFileState::Current,
        "Run `phi types tests/web/fixtures/layers` and commit the file."
    );
    let project = LoadedProject::load(&folder).unwrap();
    let mut app = project.build_app(true).unwrap();
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app.startup();
    app.step_frames(2, 1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .and_then(ScriptRuntime::first_error)
        .map(str::to_owned);
    assert_eq!(error, None);
    app
}

fn aimer(app: &mut App) -> u64 {
    let animators = app.world.query::<Animator>();
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(entity, name)| {
            name.0 == "aimer" && animators.iter().any(|(animated, _)| animated == entity)
        })
        .unwrap()
        .0
        .to_u64()
}

fn capture(app: &mut App, level: RenderLevel) -> Vec<u8> {
    if level == RenderLevel::Basic {
        let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
        with_current_frame(&mut app.world, |frame, fonts| renderer.render(frame, fonts)).unwrap();
        return renderer.rgba().to_vec();
    }
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    assert_eq!(renderer.caps().level, level);
    with_current_frame(&mut app.world, |frame, fonts| {
        renderer.render_to_rgba8(frame, fonts)
    })
    .unwrap()
}

fn run(app: &mut App, command: SceneCommand) {
    apply_scene_command(&mut app.world, command).unwrap();
    write_poses(&mut app.world).unwrap();
}

/// Counts the pixels where a channel differs by more than the noise of two renders.
fn differing_pixels(expected: &[u8], actual: &[u8]) -> usize {
    assert_eq!(expected.len(), actual.len(), "the captures differ in size");
    expected
        .chunks_exact(4)
        .zip(actual.chunks_exact(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(&a, &b)| a.abs_diff(b) > 6))
        .count()
}

fn the_aim_layer_draws_over_the_walk(level: RenderLevel) {
    let mut app = start();
    let layered = capture(&mut app, level);
    let id = aimer(&mut app);
    run(
        &mut app,
        SceneCommand::StopAnimation(StopAnimationArgs {
            id,
            layer: "upperBody".to_owned(),
            crossfade: 0.0,
        }),
    );
    let walk = capture(&mut app, level);
    run(
        &mut app,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id,
            clip: "AimWalk".to_owned(),
            from: None,
            crossfade: 0.0,
            speed: 0.0,
            looped: false,
            time: Some(0.0),
            layer: None,
        }),
    );
    let reference = capture(&mut app, level);
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        for (name, pixels) in [
            ("layer", &layered),
            ("walk", &walk),
            ("reference", &reference),
        ] {
            let file = Path::new(&dir).join(format!("{name}-{level:?}.png").to_lowercase());
            image::save_buffer(file, pixels, WIDTH, HEIGHT, image::ColorType::Rgba8).unwrap();
        }
    }
    let different = differing_pixels(&reference, &layered);
    assert!(
        different <= 64,
        "the layer pose differs at {different} pixels"
    );
    let raised = differing_pixels(&walk, &layered);
    // Clearly more than the 1024 pixels that the Chrome test accepts, so a Chrome pass without
    // the layer is very unlikely.
    assert!(raised > 3 * 1024, "the aim changes only {raised} pixels");
}

#[test]
fn full_draws_the_aim_layer_over_the_walk() {
    the_aim_layer_draws_over_the_walk(RenderLevel::Full);
}

#[test]
fn standard_draws_the_aim_layer_over_the_walk() {
    the_aim_layer_draws_over_the_walk(RenderLevel::Standard);
}

#[test]
fn basic_draws_the_aim_layer_over_the_walk() {
    the_aim_layer_draws_over_the_walk(RenderLevel::Basic);
}
