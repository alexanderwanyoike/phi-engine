//! Tests that RPC changes the environment of a game while it runs.

use std::path::Path;

use phi_core::{App, Color};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Environment, ScenePlugin};
use serde_json::json;

fn game() -> (App, RpcDispatcher) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    (app, RpcDispatcher::new(64, 64, folder))
}

#[test]
fn the_environment_method_changes_the_fog_while_the_game_runs() {
    let (mut app, mut rpc) = game();
    rpc.dispatch(&mut app, "playtest.step", json!({ "count": 2 }))
        .unwrap();

    let result = rpc
        .dispatch(
            &mut app,
            "render.environment",
            json!({
                "fog_color": { "r": 0.2, "g": 0.3, "b": 0.4, "a": 0.8 },
                "fog_density": 0.05
            }),
        )
        .unwrap();
    rpc.dispatch(&mut app, "playtest.step", json!({ "count": 1 }))
        .unwrap();

    let expected = Environment {
        fog_color: Color::rgba(0.2, 0.3, 0.4, 0.8),
        fog_density: 0.05,
        ..Default::default()
    };
    assert_eq!(result["kind"], "environment_updated");
    assert_eq!(app.world.get_resource::<Environment>(), Some(&expected));
}

#[test]
fn the_environment_method_refuses_an_unknown_name() {
    let (mut app, mut rpc) = game();

    let error = rpc
        .dispatch(&mut app, "render.environment", json!({ "fog": 0.1 }))
        .unwrap_err();

    assert!(error.contains("fog"), "{error}");
    assert_eq!(
        app.world.get_resource::<Environment>(),
        Some(&Environment::default())
    );
}

#[test]
fn the_state_of_the_engine_has_the_environment() {
    let (mut app, mut rpc) = game();

    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();

    assert_eq!(
        state["environment"],
        serde_json::to_value(Environment::default()).unwrap()
    );
}

#[test]
fn the_environment_method_changes_and_preserves_sky_light_settings() {
    let (mut app, mut rpc) = game();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({
            "sky_light_intensity": 0.8, "sky_light_rotation": 1.0
        }),
    )
    .unwrap();
    rpc.dispatch(
        &mut app,
        "render.environment",
        json!({"sky_light_intensity": 1.2}),
    )
    .unwrap();
    let state = rpc.dispatch(&mut app, "engine.state", json!({})).unwrap();
    assert_eq!(
        state["environment"]["sky_light_intensity"]
            .as_f64()
            .unwrap() as f32,
        1.2
    );
    assert_eq!(state["environment"]["sky_light_rotation"], 1.0);
}
