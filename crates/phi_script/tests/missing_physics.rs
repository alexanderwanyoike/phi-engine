//! A physics query in a project without the physics of its dimension gives an error.

use std::path::Path;

use phi_core::App;
use phi_physics::{Physics2DPlugin, Physics3DPlugin};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

/// Runs one 2D ray and one 3D ray. The script gives the two answers as one error text.
fn answers(add_physics: impl FnOnce(&mut App)) -> String {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    add_physics(&mut app);
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/missing_physics/index.ts");
    app.add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let probe = app.world.spawn();
    let script = ScriptAttachment {
        component: "QueryBothProbe".to_owned(),
        props: Default::default(),
    };
    app.world
        .insert_component(probe, ScriptComponents(vec![script]));
    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.last_error().unwrap().to_string()
}

const NO_2D: &str = "2D: The project has no 2D physics world.";
const NO_3D: &str = "3D: The project has no 3D physics world.";

#[test]
fn a_query_for_a_missing_world_gives_the_same_error_in_2d_and_3d() {
    let error = answers(|_| ());
    assert!(error.contains(NO_2D), "{error}");
    assert!(error.contains(NO_3D), "{error}");
}

#[test]
fn a_query_works_when_only_the_physics_of_its_dimension_is_there() {
    let error = answers(|app| {
        app.add_plugin(Physics2DPlugin);
    });
    assert!(error.contains("2D: nothing"), "{error}");
    assert!(error.contains(NO_3D), "{error}");

    let error = answers(|app| {
        app.add_plugin(Physics3DPlugin);
    });
    assert!(error.contains(NO_2D), "{error}");
    assert!(error.contains("3D: nothing"), "{error}");
}
