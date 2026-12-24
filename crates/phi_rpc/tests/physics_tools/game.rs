//! The game and the cases of the physics tools. The tests of RPC and of MCP use the same ones.

use std::path::Path;

use phi_core::App;
use phi_physics::{Physics2DPlugin, Physics3DPlugin, PhysicsSettings};
use phi_rpc::ProjectFolder;
use phi_scene::{CollisionLayerNames, ScenePlugin};
use serde_json::Value;

/// A game with physics and an empty scene. It has no scripts.
pub fn game() -> App {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        layers: CollisionLayerNames::new(vec!["default".to_owned(), "walls".to_owned()]).unwrap(),
        ..PhysicsSettings::default()
    });
    app.add_plugin(ScenePlugin)
        .add_plugin(Physics3DPlugin)
        .add_plugin(Physics2DPlugin);
    app
}

/// The project folder with one scene file for each dimension.
pub fn project() -> ProjectFolder {
    ProjectFolder::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_rpc/tests/physics_tools"))
}

/// The scene file for the `dimension` of a tool.
pub fn scene(dimension: &Value) -> String {
    format!("scene-{}.scn", dimension.as_str().unwrap())
}

/// Each case has the RPC method, its parameters and the answer in the scene of its dimension. The ids
/// are the ones after the first `scene.load` of a game.
pub fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!("cases.json")).unwrap()
}

/// Compares two answers. The contact point of a shape cast is not exact.
pub fn assert_same(answer: &Value, expected: &Value, call: &Value) {
    assert!(same(answer, expected), "{call}: {answer} is not {expected}");
}

fn same(answer: &Value, expected: &Value) -> bool {
    match (answer, expected) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|b| same(v, b)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Number(a), Value::Number(b)) if a.is_f64() && b.is_f64() => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 0.01
        }
        _ => answer == expected,
    }
}
