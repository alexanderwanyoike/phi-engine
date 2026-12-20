//! The material gallery example draws its 3D and 2D scenes on each render level.

use std::path::{Path, PathBuf};

use phi_engine::core::App;
use phi_engine::render::RenderLevel;
use phi_engine::scene::Camera2D;
use phi_engine::LoadedProject;
use phi_input::{InputState, KeyCode};
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

mod level_render;

const WIDTH: u32 = 640;
const HEIGHT: u32 = 360;
const LEVELS: [RenderLevel; 3] = [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic];

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/material_gallery")
}

fn assert_no_script_error(app: &App) {
    let scripts = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(scripts.first_error(), None);
}

/// Starts the 3D scene and runs it for a quarter of a second.
fn start() -> App {
    let project = LoadedProject::load(folder());
    assert!(
        project.is_ok(),
        "the example does not load: {:?}",
        project.as_ref().err()
    );
    let mut app = project.unwrap().build_app(true).expect("the app builds");
    app.world
        .resource_or_default::<UiViewport>()
        .resize(WIDTH, HEIGHT, 1.0);
    app.startup();
    app.step_frames(15, 1.0 / 60.0);
    assert_no_script_error(&app);
    app
}

/// Holds the key for the frames, then lets it go for one frame.
fn hold(app: &mut App, key: KeyCode, frames: u32) {
    for (held, frames) in [(true, frames), (false, 1)] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_key(key, held);
        app.step_frames(frames, 1.0 / 60.0);
    }
    assert_no_script_error(app);
}

fn pixel(rgba: &[u8], u: f32, v: f32) -> [u8; 3] {
    let x = (u * WIDTH as f32) as usize;
    let y = (v * HEIGHT as f32) as usize;
    let offset = (y * WIDTH as usize + x) * 4;
    [rgba[offset], rgba[offset + 1], rgba[offset + 2]]
}

fn difference(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b))).sum()
}

/// A check of a picture, with the error when it fails.
type Check = fn(&[u8], RenderLevel) -> Result<(), String>;

fn expect(name: &str, colour: [u8; 3], looks: bool) -> Result<(), String> {
    looks
        .then_some(())
        .ok_or_else(|| format!("{name} is {colour:?}"))
}

const CHECKS_3D: [Check; 7] = [
    |rgba, _| {
        let floor = pixel(rgba, 0.25, 0.86);
        expect(
            "the rough floor tile",
            floor,
            floor.iter().all(|c| *c > 120),
        )
    },
    |rgba, level| {
        // Basic draws the factors, so the metal and the rough tiles are the same colour.
        let metal = pixel(rgba, 0.72, 0.83);
        let rough = pixel(rgba, 0.25, 0.86);
        let maps = difference(metal, rough) > 120;
        expect(
            "the metal floor tile",
            metal,
            maps == (level != RenderLevel::Basic),
        )
    },
    |rgba, level| {
        // Basic ignores the emissive texture, so the rift disk is plain white.
        let [r, g, b] = pixel(rgba, 0.32, 0.47);
        let crystal = r > 200 && b > 200 && g < 190;
        expect(
            "the rift crystal",
            [r, g, b],
            crystal == (level != RenderLevel::Basic),
        )
    },
    |rgba, level| {
        // Full and Standard draw the base colour map. Basic draws the cyan emissive factor.
        let [r, g, b] = pixel(rgba, 0.66, 0.36);
        let looks = if level == RenderLevel::Basic {
            g > 180 && b > 180 && r < 200
        } else {
            r > 100 && g < 60 && b < 60
        };
        expect("the Meshy model", [r, g, b], looks)
    },
    |rgba, level| {
        // Basic draws the dark blue gradient in place of the aurora.
        let [r, g, b] = pixel(rgba, 0.2, 0.17);
        let looks = if level == RenderLevel::Basic {
            b > r && b > g && g < 60
        } else {
            g > 180 && r < 150
        };
        expect("the aurora sky", [r, g, b], looks)
    },
    |rgba, level| {
        // The occlusion map darkens the sky that the rim of a metal tile reflects.
        let rim = pixel(rgba, 0.553, 0.861);
        let middle = pixel(rgba, 0.656, 0.861);
        let sum = |colour: [u8; 3]| colour.iter().map(|c| u32::from(*c)).sum::<u32>();
        let occluded = sum(rim) + 80 < sum(middle);
        expect(
            "the occluded rim of the metal tile",
            rim,
            occluded == (level != RenderLevel::Basic),
        )
    },
    |rgba, level| {
        // The normal map turns the near bevel of a metal tile to the light.
        let [r, g, b] = pixel(rgba, 0.83, 0.922);
        let bright = r > 150 && g > 150 && b > 150;
        expect(
            "the lit bevel of the metal tile",
            [r, g, b],
            bright == (level != RenderLevel::Basic),
        )
    },
];

const CHECKS_2D: [Check; 4] = [
    |rgba, level| {
        // Basic has no sky shaders, so it draws the plain gradient and no hills.
        let [r, g, b] = pixel(rgba, 0.08, 0.55);
        let hill = g < 60 && b > r;
        expect(
            "the far hill",
            [r, g, b],
            hill == (level != RenderLevel::Basic),
        )
    },
    |rgba, _| {
        let [r, g, b] = pixel(rgba, 0.28, 0.62);
        expect("the tower sprite", [r, g, b], r > 200 && g > 120 && b < 100)
    },
    |rgba, _| {
        let [r, g, b] = pixel(rgba, 0.5, 0.05);
        expect("the dusk sky top", [r, g, b], b > r && b > g)
    },
    |rgba, _| {
        let [r, g, b] = pixel(rgba, 0.85, 0.45);
        expect("the dusk sky low", [r, g, b], r > b)
    },
];

fn check_levels(app: &mut App, scene: &str, checks: &[Check], failures: &mut Vec<String>) {
    for level in LEVELS {
        let rgba = level_render::render(app, level, WIDTH, HEIGHT);
        let name = format!("{scene}-{level:?}");
        if let Ok(folder) = std::env::var("PHI_SCREENSHOT_DIR") {
            image::RgbaImage::from_raw(WIDTH, HEIGHT, rgba.clone())
                .unwrap()
                .save(Path::new(&folder).join(format!("material-gallery-{name}.png")))
                .unwrap();
        }
        failures.extend(
            checks
                .iter()
                .filter_map(|check| check(&rgba, level).err())
                .map(|error| format!("{name}: {error}")),
        );
    }
}

#[test]
fn both_gallery_scenes_draw_their_materials_on_each_level() {
    let mut app = start();
    let mut failures = Vec::new();
    check_levels(&mut app, "3d", &CHECKS_3D, &mut failures);
    hold(&mut app, KeyCode::Space, 1);
    app.step_frames(15, 1.0 / 60.0);
    check_levels(&mut app, "2d", &CHECKS_2D, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_pan_keys_move_the_2d_camera() {
    let mut app = start();
    hold(&mut app, KeyCode::Space, 1);
    app.step_frames(5, 1.0 / 60.0);
    let start = app.world.get_resource::<Camera2D>().unwrap().position.x;

    hold(&mut app, KeyCode::D, 30);

    let end = app.world.get_resource::<Camera2D>().unwrap().position.x;
    assert!(end - start > 1.0, "the camera moved from {start} to {end}");
}

#[test]
fn the_sky_key_turns_the_aurora_violet_with_environment_set() {
    let mut app = start();

    hold(&mut app, KeyCode::C, 1);
    app.step_frames(5, 1.0 / 60.0);

    let rgba = level_render::render(&mut app, RenderLevel::Standard, WIDTH, HEIGHT);
    let [r, g, b] = pixel(&rgba, 0.2, 0.17);
    assert!(r > g && b > g, "the aurora is {:?}", [r, g, b]);
}
