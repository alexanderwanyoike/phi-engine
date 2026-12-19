//! An agent makes a one-shot burst over the RPC, steps frames and captures it with no display.

#![cfg(all(not(target_arch = "wasm32"), feature = "live_tools"))]

use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Color, Transform3D, Vec3};
use phi_particles::ParticlesPlugin;
use phi_render::RenderPlugin;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Camera3D, Environment, ScenePlugin};
use serde_json::{json, Value};

const HIT_BURST: &str = "assets/effects/hit-burst.vfx";

fn hit_burst() -> Value {
    json!({ "emitters": [{
        "name": "hit", "lifetime": 0.4, "rate": 0, "duration": 0.1,
        "bursts": [{ "time": 0, "count": 24 }],
        "speed": [1.5, 3], "spread_degrees": 180, "size": [0.15, 0.25],
        "color": [4, 1.6, 0.4, 1], "shape": "circle", "blend": "add"
    }] })
}

fn burst_app() -> App {
    let reader = MemoryReader::default();
    reader
        .insert(HIT_BURST, hit_burst().to_string().into_bytes())
        .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin)
        .add_plugin(ParticlesPlugin)
        .add_plugin(RenderPlugin);
    app.world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 1.0, 5.0),
        target: Vec3::new(0.0, 0.6, 0.0),
        fov_y_degrees: 50.0,
        ..Default::default()
    });
    app.world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        ..Default::default()
    });
    app
}

/// The pixels where the orange of the sparks is far above the black sky.
fn orange_pixels(pixels: &[u8]) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|pixel| pixel[0] > 150 && pixel[0] > pixel[2].saturating_add(40))
        .count()
}

#[test]
fn an_agent_makes_a_one_shot_burst_and_captures_it_with_no_display() {
    let mut app = burst_app();
    let entity = app.world.spawn();
    app.world
        .insert_component(entity, Transform3D::from_xyz(0.0, 0.6, 0.0));
    let id = entity.to_u64();
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(320, 200, ProjectFolder::new(folder.path()));
    let mut call = |app: &mut App, method: &str, params: Value| {
        rpc.dispatch(app, method, params)
            .unwrap_or_else(|error| panic!("{method}: {error}"))
    };

    call(
        &mut app,
        "particles.set",
        json!({ "id": id, "effect": HIT_BURST, "seed": 3, "despawn_when_done": true }),
    );
    call(
        &mut app,
        "playtest.step",
        json!({ "count": 6, "dt": 0.016666668 }),
    );
    let state = call(&mut app, "particles.state", json!({ "id": id }));
    assert_eq!(state["emitters"][0]["count"], 24);
    assert_eq!(state["finished"], false);
    let capture = call(
        &mut app,
        "render.capture",
        json!({ "file_name": "hit-burst-frame-6.png" }),
    );
    let saved = capture["saved_path"].as_str().unwrap();
    let pixels = image::open(saved).unwrap().to_rgba8().into_raw();
    if let Some(dir) = std::env::var_os("PHI_PARTICLE_CAPTURE_DIR") {
        std::fs::copy(saved, Path::new(&dir).join("hit-burst-frame-6.png")).unwrap();
    }
    assert!(orange_pixels(&pixels) > 100, "{}", orange_pixels(&pixels));

    call(&mut app, "playtest.step", json!({ "count": 30 }));
    assert!(!app.world.is_alive(entity), "the finished burst despawns");
    let list = call(&mut app, "scene.list", json!({}));
    assert_eq!(list["count"], 0);
}
