//! A script gives a mesh a normal map, and a headless capture on Full shows the bumps.

#![cfg(feature = "live_tools")]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color, Vec3};
use phi_engine::LoadedProject;
use phi_render::{RenderPreference, RenderSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Camera3D, DirectionalLight, Environment};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::json;

const DT: f32 = 1.0 / 60.0;
const RIDGE: &str = "assets/images/ridge.png";
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
/// The plane is 2 units wide at 4 units from a camera with a 50 degree field of view, so the
/// texel centres at u = 0.25 and u = 0.75 are 24 pixels from the middle.
const TEXEL_OFFSET: u32 = 24;

/// The left texel leans to the left and the right texel leans to the right, as the two sides of
/// a ridge. Each holds the linear normal (x, 0, 0.8) as (n + 1) / 2.
fn ridge_png() -> Vec<u8> {
    let pixels = [51, 128, 230, 255, 204, 128, 230, 255];
    let mut bytes = Vec::new();
    image::RgbaImage::from_raw(2, 1, pixels.to_vec())
        .unwrap()
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

/// A plane that faces the camera, with the `RidgeMap` script, under a sun from the left.
fn start() -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_normal_map/scripts/index.ts");
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Ridge",
            "transform3d": {
                "position": [0, 0, 0],
                "rotation": [std::f32::consts::FRAC_1_SQRT_2, 0, 0, std::f32::consts::FRAC_1_SQRT_2],
                "scale": [2, 2, 2],
            },
            "mesh3d": {
                "shape": "plane",
                "material": {
                    "albedo": [0.8, 0.3, 0.2, 1], "metallic": 0, "roughness": 0.8,
                    "emissive": [0, 0, 0, 1], "emissive_strength": 0,
                },
                "visible": true,
            },
            "scripts": [{ "component": "RidgeMap", "props": {} }],
        }],
    });
    let reader = MemoryReader::default();
    reader.insert(RIDGE, ridge_png()).unwrap();
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Script normal map'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap();
    app.insert_resource(RenderSettings {
        level: RenderPreference::Full,
    })
    .insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    })
    .insert_resource(DirectionalLight {
        direction: Vec3::new(1.0, 0.0, -1.0).normalize(),
        intensity: 1.0,
        ..Default::default()
    })
    .insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::rgb(0.05, 0.05, 0.05),
        ground_ambient: Color::rgb(0.05, 0.05, 0.05),
        ..Default::default()
    });
    app
}

fn step(app: &mut App) {
    app.step_frames(1, DT);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// Captures the frame on Full and gives the brightness of the left texel less the right texel.
fn capture(rpc: &mut RpcDispatcher, app: &mut App, name: &str) -> i32 {
    let captured = rpc
        .dispatch(app, "render.capture", json!({ "file_name": name }))
        .unwrap();
    let picture = image::open(captured["saved_path"].as_str().unwrap())
        .unwrap()
        .to_rgb8();
    let brightness = |x: u32| -> i32 {
        let pixel = picture.get_pixel(x, HEIGHT / 2);
        pixel.0.iter().map(|&value| i32::from(value)).sum()
    };
    brightness(WIDTH / 2 - TEXEL_OFFSET) - brightness(WIDTH / 2 + TEXEL_OFFSET)
}

#[test]
fn a_script_normal_map_shows_its_bumps_in_a_capture_on_full() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("script_normal_map_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut rpc = RpcDispatcher::new(WIDTH, HEIGHT, ProjectFolder::new(&folder));
    let mut app = start();
    step(&mut app);
    let flat = capture(&mut rpc, &mut app, "flat.png");

    step(&mut app);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server
        .wait_ready(&[AssetPath::new(RIDGE).unwrap()], Duration::from_secs(5))
        .unwrap();
    step(&mut app);
    let ridge = capture(&mut rpc, &mut app, "ridge.png");

    assert!(flat.abs() <= 6, "the plane with no map has a ridge: {flat}");
    assert!(
        ridge > 60,
        "with the sun on the left, the left side of the ridge is not brighter: {ridge}"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}
