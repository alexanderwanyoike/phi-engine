//! The game of the physics tools. The tests of RPC, MCP and the CLI use the same one.

use std::path::Path;

use phi_core::App;
use phi_physics::{Physics2DPlugin, Physics3DPlugin, PhysicsSettings};
use phi_rpc::ProjectFolder;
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

/// The project folder with the scene files of the cases.
pub fn project() -> ProjectFolder {
    ProjectFolder::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_rpc/tests/physics_tools"))
}
