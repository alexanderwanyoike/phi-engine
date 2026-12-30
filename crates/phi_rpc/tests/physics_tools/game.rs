//! The game of the physics tools. The tests of RPC, MCP and the CLI use the same one.

use phi_core::App;
use phi_physics::{Physics2DPlugin, Physics3DPlugin, PhysicsSettings};
use phi_scene::{CollisionLayerNames, ScenePlugin};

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
