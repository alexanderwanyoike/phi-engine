//! Tests that a headless capture on Full shows a `scene.update` material change.

use phi_core::{App, Color, Vec3};
use phi_render::{RenderPreference, RenderSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Camera3D, DirectionalLight, Environment};
use serde_json::json;

/// The brightness of the left and the right face of the turned cube.
fn faces(path: &str) -> [i32; 2] {
    let picture = image::open(path).unwrap().to_rgb8();
    let (width, height) = picture.dimensions();
    [0.42, 0.58].map(|u| {
        let pixel = picture.get_pixel((u * width as f32) as u32, height / 2);
        pixel.0.iter().map(|&value| i32::from(value)).sum()
    })
}

fn capture(rpc: &mut RpcDispatcher, app: &mut App, name: &str) -> String {
    let captured = rpc
        .dispatch(app, "render.capture", json!({ "file_name": name }))
        .unwrap();
    captured["saved_path"].as_str().unwrap().to_owned()
}

#[test]
fn a_capture_on_full_shows_the_cube_turn_unlit() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("scene_update_material_{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut app = App::new();
    app.insert_resource(RenderSettings {
        level: RenderPreference::Full,
    })
    .insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    })
    .insert_resource(DirectionalLight {
        direction: Vec3::new(-1.0, -0.2, -0.4).normalize(),
        intensity: 2.0,
        ..Default::default()
    })
    .insert_resource(Environment {
        sky_ambient: Color::rgb(0.05, 0.05, 0.05),
        ground_ambient: Color::rgb(0.05, 0.05, 0.05),
        ..Default::default()
    });
    let mut rpc = RpcDispatcher::new(320, 180, ProjectFolder::new(&folder));
    let cube = rpc
        .dispatch(
            &mut app,
            "scene.spawn3d",
            json!({ "shape": "cube", "albedo": [0.2, 0.5, 1.0, 1.0], "scale": [1.4, 1.4, 1.4] }),
        )
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    rpc.dispatch(
        &mut app,
        "scene.update",
        json!({ "id": cube, "rotation": 0.7 }),
    )
    .unwrap();
    let lit = faces(&capture(&mut rpc, &mut app, "lit.png"));

    rpc.dispatch(
        &mut app,
        "scene.update",
        json!({ "id": cube, "material": { "unlit": true } }),
    )
    .unwrap();
    let unlit = faces(&capture(&mut rpc, &mut app, "unlit.png"));

    assert!(
        (lit[0] - lit[1]).abs() > 60,
        "the sun lights the two faces of the lit cube alike: {lit:?}"
    );
    assert!(
        (unlit[0] - unlit[1]).abs() <= 6,
        "the two faces of the unlit cube differ: {unlit:?}"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}
