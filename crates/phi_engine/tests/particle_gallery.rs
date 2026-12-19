//! The particle gallery example runs its effects headless in 2D and in 3D.

use std::collections::BTreeSet;
use std::path::Path;

use phi_engine::asset::AssetServer;
use phi_engine::core::App;
use phi_engine::render::{with_frame, FrameDesc, HeadlessRenderer, RenderLevel};
use phi_engine::render_cpu::CpuRenderer;
use phi_engine::scene::{ParticlePlace, Particles};
use phi_engine::LoadedProject;
use phi_input::{InputState, KeyCode};
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

const SCENES: [(&str, bool); 2] = [
    ("scenes/gallery-3d.scn", true),
    ("scenes/gallery-2d.scn", false),
];

const EFFECTS: [&str; 4] = [
    "assets/effects/ring-sparks.vfx",
    "assets/effects/smoke-column.vfx",
    "assets/effects/fire.vfx",
    "assets/effects/trail.vfx",
];

const WIDTH: u32 = 640;
const HEIGHT: u32 = 360;

/// Runs the scene for one second.
fn run(scene: &str) -> App {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/particle_gallery");
    let project = LoadedProject::load(folder);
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
    app.step_frames(60, 1.0 / 60.0);
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None, "{scene}");
    app
}

/// The effects of the draws with live particles, and the draws in the wrong dimension.
fn drawn_effects(app: &App, in_3d: bool) -> (BTreeSet<String>, usize) {
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    let mut wrong_place = 0;
    let effects = frame
        .particles
        .draws
        .draws
        .iter()
        .filter(|draw| !draw.instances.is_empty())
        .inspect(|draw| {
            if matches!(draw.place, ParticlePlace::ThreeD { .. }) != in_3d {
                wrong_place += 1;
            }
        })
        .filter_map(|draw| app.world.get_component::<Particles>(draw.entity))
        .filter_map(|particles| server.path(particles.effect))
        .map(ToString::to_string)
        .collect();
    (effects, wrong_place)
}

/// Presses Space for one frame, then runs the new scene for half a second.
fn press_space(app: &mut App) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_key(KeyCode::Space, held);
        app.step_frames(1, 1.0 / 60.0);
    }
    app.step_frames(30, 1.0 / 60.0);
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None);
}

#[test]
fn space_switches_between_the_3d_and_the_2d_gallery() {
    let mut app = run("scenes/gallery-3d.scn");
    for in_3d in [false, true] {
        press_space(&mut app);
        let (effects, wrong_place) = drawn_effects(&app, in_3d);
        assert_eq!(effects.len(), EFFECTS.len(), "in 3D: {in_3d}");
        assert_eq!(
            wrong_place, 0,
            "in 3D: {in_3d}: draws in the other dimension"
        );
    }
}

#[test]
fn each_gallery_scene_draws_its_four_effects() {
    for (scene, in_3d) in SCENES {
        let app = run(scene);
        let (effects, wrong_place) = drawn_effects(&app, in_3d);
        let expected: BTreeSet<String> = EFFECTS.map(str::to_owned).into();
        assert_eq!(effects, expected, "{scene}");
        assert_eq!(wrong_place, 0, "{scene}: draws in the wrong dimension");
    }
}

/// Tells if an RGB pixel has the colour of one effect.
type Look = fn([u8; 3]) -> bool;

/// Each effect has a quarter of the picture, from left to right: the cyan ring sparks, the grey
/// smoke, the orange fire and the magenta trail.
const LOOKS: [(&str, Look); 4] = [
    ("ring sparks", |[r, g, b]| b > 180 && g > 120 && r < 160),
    ("smoke", |[r, g, b]| {
        r > 90 && r.abs_diff(g) < 25 && g.abs_diff(b) < 30
    }),
    ("fire", |[r, g, b]| r > 200 && g > 90 && b < 120),
    ("trail", |[r, g, b]| r > 150 && b > 150 && g < 150),
];

/// The fewest pixels of a look in its quarter. The captures show at least 119.
const MIN_LOOK_PIXELS: usize = 60;

/// The pixels of each look in its quarter of the picture.
fn look_pixels(rgba: &[u8]) -> [usize; 4] {
    let mut counts = [0; 4];
    for (index, pixel) in rgba.chunks_exact(4).enumerate() {
        let quarter = (index as u32 % WIDTH) * 4 / WIDTH;
        let (_, looks) = LOOKS[quarter as usize];
        if looks([pixel[0], pixel[1], pixel[2]]) {
            counts[quarter as usize] += 1;
        }
    }
    counts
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

#[test]
fn each_gallery_scene_shows_its_effects_on_each_level() {
    let mut failures = Vec::new();
    for (scene, _) in SCENES {
        let mut app = run(scene);
        for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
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
            let counts = look_pixels(&rgba);
            for ((look, _), count) in LOOKS.iter().zip(counts) {
                if count < MIN_LOOK_PIXELS {
                    failures.push(format!("{name}: {count} pixels of the {look}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
