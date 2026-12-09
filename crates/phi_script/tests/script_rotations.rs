//! Tests that 3D rotations move between Rust and the scripts as quaternions.

use std::path::Path;

use phi_core::{App, Entity, Name, Quat, Transform3D, Vec3};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

/// A turned rotation whose four `f32` numbers give a length of exactly 1.
const TURNED: [f32; 4] = [0.5, -0.5, 0.5, 0.5];

/// Starts the scripts with one entity that has the transform and the component.
fn start_with(component: &str, props: serde_json::Value, start: Transform3D) -> (App, Entity) {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_rotations/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));

    let entity = app.world.spawn();
    app.world.insert_component(entity, start);
    let serde_json::Value::Object(props) = props else {
        panic!("the props are not an object");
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

/// Starts the component with `rotation` as `f64` numbers in its props.
fn start(component: &str, rotation: [f64; 4]) -> (App, Entity) {
    let props = json!({ "rotation": rotation });
    start_with(component, props, Transform3D::default())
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
    let (mut app, entity) = start_with("CopyRotation", json!({}), Transform3D::default());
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

#[test]
fn a_script_reads_the_normalized_rotation_that_rust_gets() {
    let (mut app, entity) = start("SetAndRead", [0.0, 1.0, 0.0, 1.0]);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    let t = transform(&app, entity);
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let expected = Quat::from_xyzw(0.0, half, 0.0, half);
    assert!(
        t.rotation.abs_diff_eq(expected, 1e-6),
        "Rust has {:?}",
        t.rotation
    );
    let read = Quat::from_xyzw(t.position.x, t.position.y, t.position.z, t.scale.x);
    assert!(read.abs_diff_eq(expected, 1e-6), "the script read {read:?}");
    let yaw = t.scale.y;
    assert!(
        (yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6,
        "the script read a yaw of {yaw}"
    );
}

#[test]
fn a_zero_rotation_throws_at_the_set_and_the_entity_keeps_its_rotation() {
    let (mut app, entity) = start("SetRotation", [0.0; 4]);
    app.step_frames(2, 1.0 / 60.0);
    let error = last_error(&app).expect("the set did not throw");
    let message = "Transform3D.rotation needs a quaternion with a length, such as \
                   Quaternion.Identity. It got (0, 0, 0, 0).";
    assert!(
        error.contains(message),
        "the set gave another error: {error}"
    );
    assert_eq!(transform(&app, entity).rotation, Quat::IDENTITY);
}

/// Runs `TurnOnce` with a helper, on an entity with a position and a rotation.
fn turn_once(helper: &str, inputs: [f64; 3], position: Vec3, rotation: Quat) -> Transform3D {
    let start = Transform3D {
        position,
        rotation,
        ..Transform3D::default()
    };
    let props = json!({ "helper": helper, "inputs": inputs });
    let (mut app, entity) = start_with("TurnOnce", props, start);
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    transform(&app, entity)
}

fn expect_rotation(actual: Quat, expected: Quat, what: &str) {
    assert!(
        actual.abs_diff_eq(expected, 1e-5),
        "{what}: the script gave {actual:?}, glam gives {expected:?}"
    );
}

#[test]
fn rotate_y_turns_around_the_world_y_axis_as_bevy_does() {
    let start = Quat::from_rotation_x(0.6);
    let turned = turn_once("rotateY", [0.7, 0.0, 0.0], Vec3::ZERO, start);
    expect_rotation(
        turned.rotation,
        Quat::from_rotation_y(0.7) * start,
        "rotateY",
    );
}

#[test]
fn look_at_turns_minus_z_to_the_target() {
    let position = Vec3::new(1.0, 2.0, 3.0);
    let target = Vec3::new(4.0, 1.0, -1.0);
    let turned = turn_once(
        "lookAt",
        target.to_array().map(f64::from),
        position,
        Quat::IDENTITY,
    );
    let forward = turned.rotation * Vec3::NEG_Z;
    let expected = (target - position).normalize();
    assert!(
        forward.abs_diff_eq(expected, 1e-5),
        "-Z points to {forward:?}, not to {expected:?}"
    );
    let right = turned.rotation * Vec3::X;
    assert!(
        right.y.abs() < 1e-5,
        "the entity rolled: right is {right:?}"
    );
}

#[test]
fn set_euler_sets_the_rotation_of_the_angles_in_the_default_order() {
    let turned = turn_once("setEuler", [20.0, 90.0, -10.0], Vec3::ZERO, Quat::IDENTITY);
    let [pitch, yaw, roll] = [20.0_f32, 90.0, -10.0].map(f32::to_radians);
    let expected = Quat::from_euler(glam::EulerRot::YXZ, yaw, pitch, roll);
    expect_rotation(turned.rotation, expected, "setEuler");
}

#[test]
fn euler_gives_the_angles_of_the_rotation_in_the_default_order() {
    let rotation = Quat::from_euler(glam::EulerRot::YXZ, 1.2, -0.4, 0.3);
    let read = turn_once("euler", [0.0; 3], Vec3::ZERO, rotation);
    let expected = Vec3::new(-0.4, 1.2, 0.3);
    assert!(
        read.position.abs_diff_eq(expected, 1e-5),
        "the script read {:?}, not {expected:?}",
        read.position
    );
}
