//! Tests that 3D rotations move between Rust and the scripts as quaternions.

use std::path::Path;

use phi_core::{App, Entity, Name, Quat, Transform3D, Vec3};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

/// A turned rotation whose four `f32` numbers give a length of exactly 1.
const TURNED: [f32; 4] = [0.5, -0.5, 0.5, 0.5];

/// Starts the scripts with one entity that has a 3D transform and the component. The scripts
/// get `rotation` as `f64` numbers.
fn start(component: &str, rotation: [f64; 4]) -> (App, Entity) {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_rotations/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));

    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    let serde_json::Value::Object(props) = json!({ "rotation": rotation }) else {
        unreachable!("json! of an object gives an object");
    };
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props,
        }]),
    );
    (app, entity)
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

fn transform(app: &App, entity: Entity) -> Transform3D {
    *app.world.get_component::<Transform3D>(entity).unwrap()
}

#[test]
fn rust_reads_the_four_numbers_of_a_rotation_that_a_script_sets() {
    let (mut app, entity) = start("SetRotation", TURNED.map(f64::from));
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    assert_eq!(transform(&app, entity).rotation.to_array(), TURNED);
}

#[test]
fn rust_reads_the_four_numbers_of_a_rotation_that_a_script_spawns() {
    let (mut app, _) = start("SpawnTurned", TURNED.map(f64::from));
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    let turned = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "turned")
        })
        .expect("the script did not spawn the entity");
    assert_eq!(transform(&app, turned).rotation.to_array(), TURNED);
}

#[test]
fn a_script_reads_the_four_numbers_of_a_rotation_from_rust() {
    let (mut app, entity) = start("CopyRotation", TURNED.map(f64::from));
    let rotation = Quat::from_array(TURNED);
    app.world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .rotation = rotation;
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    let copied = transform(&app, entity);
    let [x, y, z] = copied.position.to_array();
    assert_eq!([x, y, z, copied.scale.x], TURNED);
}

#[test]
fn rust_normalizes_a_rotation_from_a_script() {
    let (mut app, entity) = start("SetRotation", [0.0, 0.0, 2.0, 0.0]);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    assert_eq!(
        transform(&app, entity).rotation,
        Quat::from_xyzw(0.0, 0.0, 1.0, 0.0)
    );
}

/// Expects a command error for the rotation, with the other values of the transform applied.
fn expect_refused(rotation: [f64; 4], shown: &str) {
    let (mut app, entity) = start("SetRotation", rotation);
    app.step_frames(2, 1.0 / 60.0);
    let error = last_error(&app).expect("Rust did not refuse the rotation");
    assert!(
        error.contains(&format!("the rotation {shown}")),
        "Rust gave another error: {error}"
    );
    let kept = transform(&app, entity);
    assert_eq!(kept.rotation, Quat::IDENTITY, "Rust changed the rotation");
    assert_eq!(kept.position, Vec3::X, "Rust did not apply the position");
}

#[test]
fn rust_refuses_a_zero_rotation() {
    expect_refused([0.0; 4], "[0.0, 0.0, 0.0, 0.0]");
}

#[test]
fn rust_refuses_a_rotation_that_is_not_finite_in_f32() {
    // 1e39 is a finite number in the scripts, but it is too large for an f32.
    expect_refused([1e39, 0.0, 0.0, 1.0], "[inf, 0.0, 0.0, 1.0]");
}
