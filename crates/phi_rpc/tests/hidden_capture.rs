//! A tool that changes `hidden` between two frames gets the right picture from `render.capture`,
//! also while the game is paused.

use phi_core::{App, Color, PauseReason, Time, Vec3};
use phi_render::{RenderPreference, RenderSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Camera3D, Environment};
use serde_json::json;

/// The brightness of the middle of the picture, where the cube is.
fn middle(path: &str) -> i32 {
    let picture = image::open(path).unwrap().to_rgb8();
    let (width, height) = picture.dimensions();
    let pixel = picture.get_pixel(width / 2, height / 2);
    pixel.0.iter().map(|&value| i32::from(value)).sum()
}

fn capture(rpc: &mut RpcDispatcher, app: &mut App, name: &str) -> i32 {
    let captured = rpc
        .dispatch(app, "render.capture", json!({ "file_name": name }))
        .unwrap();
    middle(captured["saved_path"].as_str().unwrap())
}

#[test]
fn a_capture_shows_a_change_of_hidden_in_a_pause() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("hidden_capture_{}", std::process::id()));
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
    .insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        ..Default::default()
    });
    app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    let mut rpc = RpcDispatcher::new(160, 90, ProjectFolder::new(&folder));
    let cube = rpc
        .dispatch(
            &mut app,
            "scene.spawn3d",
            json!({ "shape": "cube", "emissive_strength": 4.0, "albedo": [1, 1, 1, 1] }),
        )
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    let shown = capture(&mut rpc, &mut app, "shown.png");
    let update = |rpc: &mut RpcDispatcher, app: &mut App, hidden: bool| {
        rpc.dispatch(app, "scene.update", json!({ "id": cube, "hidden": hidden }))
            .unwrap();
    };
    update(&mut rpc, &mut app, true);
    let hidden = capture(&mut rpc, &mut app, "hidden.png");
    update(&mut rpc, &mut app, false);
    let shown_again = capture(&mut rpc, &mut app, "shown_again.png");
    assert!(
        shown > hidden + 150 && shown_again > hidden + 150,
        "the middle of the picture is {shown}, then {hidden} when hidden, then {shown_again}"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}
