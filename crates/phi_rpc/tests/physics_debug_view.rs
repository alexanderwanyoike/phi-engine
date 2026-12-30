//! An agent turns on the debug view and sees the colliders in a capture.

#[path = "physics_tools/game.rs"]
mod game;

use std::path::Path;

use phi_core::App;
use phi_render::{RenderPreference, RenderSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

const PHI_TOML: &str = "[project]\nname = 'Colliders'\n\n[physics]\ndebug_view = false\n";

/// One collider with nothing to draw, in front of the camera of its dimension.
fn scene(dimension: &str) -> Value {
    let transform = format!("transform{dimension}");
    let collider = format!("collider{dimension}");
    let place = if dimension == "2d" {
        json!({ "position": [0.0, 0.0], "rotation": 0.0, "scale": [1.0, 1.0], "z": 0.0 })
    } else {
        json!({ "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0] })
    };
    json!({
        "version": 19,
        "camera2d": { "position": [0.0, 0.0], "half_height": 4.0, "clear_color": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 } },
        "camera3d": { "position": [0.0, 1.0, 5.0], "target": [0.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov_y_degrees": 50.0, "near": 0.1, "far": 100.0 },
        "entities": [{ "name": "Wall", transform: place, collider: {} }]
    })
}

fn capture(rpc: &mut RpcDispatcher, app: &mut App) -> image::RgbaImage {
    let answer = rpc
        .dispatch(app, "render.capture", json!({ "file_name": "view.png" }))
        .unwrap();
    image::open(answer["saved_path"].as_str().unwrap())
        .unwrap()
        .to_rgba8()
}

fn changed(before: &image::RgbaImage, after: &image::RgbaImage) -> usize {
    before
        .pixels()
        .zip(after.pixels())
        .filter(|(before, after)| before != after)
        .count()
}

fn check(level: RenderPreference, dimension: &str) {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "physics_debug_view_{level:?}_{dimension}_{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("phi.toml"), PHI_TOML).unwrap();
    std::fs::write(folder.join("main.scn"), scene(dimension).to_string()).unwrap();
    let mut app = game::game();
    app.insert_resource(RenderSettings { level });
    let mut rpc = RpcDispatcher::new(96, 72, ProjectFolder::new(&folder));
    rpc.dispatch(&mut app, "scene.load", json!({ "path": "main.scn" }))
        .unwrap();

    let plain = capture(&mut rpc, &mut app);
    for (debug_view, has_lines) in [(true, true), (false, false)] {
        let change = json!({ "debug_view": debug_view });
        rpc.dispatch(&mut app, "physics.set_settings", change)
            .unwrap();
        let changed = changed(&plain, &capture(&mut rpc, &mut app));
        assert_eq!(
            changed > 30,
            has_lines,
            "{level:?} {dimension}: {changed} pixels changed"
        );
    }
    let toml = std::fs::read_to_string(folder.join("phi.toml")).unwrap();
    assert_eq!(toml, PHI_TOML);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_capture_shows_the_lines_of_a_2d_collider_after_the_debug_view_goes_on() {
    check(RenderPreference::Standard, "2d");
    check(RenderPreference::Basic, "2d");
}

#[test]
fn a_capture_shows_the_lines_of_a_3d_collider_after_the_debug_view_goes_on() {
    check(RenderPreference::Standard, "3d");
    check(RenderPreference::Basic, "3d");
}
