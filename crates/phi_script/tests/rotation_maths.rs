//! Tests the `Quaternion` and `Euler` maths of `phi-engine/math` against glam.

use std::f32::consts::FRAC_PI_2;
use std::path::Path;

use glam::{EulerRot, Mat3, Quat, Vec3};
use phi_core::{App, Entity, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

/// The scripts calculate in `f64` and glam in `f32`.
const TOLERANCE: f32 = 1e-5;

/// Each `Euler` order, its glam rotation and the axis of each angle in the sequence.
const ORDERS: [(&str, EulerRot, [usize; 3]); 6] = [
    ("XYZ", EulerRot::XYZ, [0, 1, 2]),
    ("XZY", EulerRot::XZY, [0, 2, 1]),
    ("YXZ", EulerRot::YXZ, [1, 0, 2]),
    ("YZX", EulerRot::YZX, [1, 2, 0]),
    ("ZXY", EulerRot::ZXY, [2, 0, 1]),
    ("ZYX", EulerRot::ZYX, [2, 1, 0]),
];

/// Angles away from the poles of each order.
const ANGLES: [f32; 3] = [0.3, -1.1, 0.7];

struct Case {
    maths: &'static str,
    order: &'static str,
    inputs: Vec<f32>,
}

fn case(maths: &'static str, order: &'static str, inputs: &[f32]) -> Case {
    Case {
        maths,
        order,
        inputs: inputs.to_vec(),
    }
}

fn app() -> App {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rotation_maths/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    app
}

fn start(component: &str, props: serde_json::Value) -> App {
    let mut app = app();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(entity, script(component, props));
    app
}

fn script(component: &str, props: serde_json::Value) -> ScriptComponents {
    let serde_json::Value::Object(props) = props else {
        panic!("the props are not an object");
    };
    ScriptComponents(vec![ScriptAttachment {
        component: component.to_string(),
        props,
    }])
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

/// Runs each case on its own entity, and gives the six numbers that each script wrote.
fn run(cases: &[Case]) -> Vec<[f32; 6]> {
    let mut app = app();
    let entities: Vec<Entity> = cases
        .iter()
        .map(|case| {
            let entity = app.world.spawn();
            app.world.insert_component(entity, Transform3D::default());
            let props = json!({ "maths": case.maths, "order": case.order, "inputs": case.inputs });
            app.world
                .insert_component(entity, script("RotationCase", props));
            entity
        })
        .collect();
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None);
    entities
        .iter()
        .map(|&entity| {
            let t = app.world.get_component::<Transform3D>(entity).unwrap();
            let [x, y, z] = t.position.to_array();
            let [sx, sy, sz] = t.scale.to_array();
            [x, y, z, sx, sy, sz]
        })
        .collect()
}

fn run_one(case: Case) -> [f32; 6] {
    run(&[case])[0]
}

fn quaternion(result: [f32; 6]) -> Quat {
    Quat::from_xyzw(result[0], result[1], result[2], result[3])
}

fn vector(result: [f32; 6]) -> Vec3 {
    Vec3::new(result[0], result[1], result[2])
}

fn expect_quaternion(result: [f32; 6], expected: Quat, what: &str) {
    assert!(
        quaternion(result).abs_diff_eq(expected, TOLERANCE),
        "{what}: the script gave {:?}, glam gives {expected:?}",
        quaternion(result)
    );
}

fn expect_vector(result: [f32; 6], expected: Vec3, what: &str) {
    assert!(
        vector(result).abs_diff_eq(expected, TOLERANCE),
        "{what}: the script gave {:?}, glam gives {expected:?}",
        vector(result)
    );
}

/// glam takes the angles in the sequence of the order, and `Euler` keeps one angle for each axis.
fn glam_from_euler(rotation: EulerRot, sequence: [usize; 3], angles: [f32; 3]) -> Quat {
    let [i, j, k] = sequence.map(|axis| angles[axis]);
    Quat::from_euler(rotation, i, j, k)
}

fn glam_to_euler(q: Quat, rotation: EulerRot, sequence: [usize; 3]) -> Vec3 {
    let (i, j, k) = q.to_euler(rotation);
    let mut angles = Vec3::ZERO;
    angles[sequence[0]] = i;
    angles[sequence[1]] = j;
    angles[sequence[2]] = k;
    angles
}

/// Bevy's `Transform::look_to`, with glam.
fn bevy_look_to(forward: Vec3, up: Vec3) -> Quat {
    let back = -forward.try_normalize().unwrap_or(Vec3::NEG_Z);
    let up = up.try_normalize().unwrap_or(Vec3::Y);
    let right = up
        .cross(back)
        .try_normalize()
        .unwrap_or_else(|| up.any_orthonormal_vector());
    let up = back.cross(right);
    Quat::from_mat3(&Mat3::from_cols(right, up, back))
}

/// A turned rotation with no special angle, as `[x, y, z, w]`.
fn turned() -> Quat {
    Quat::from_euler(EulerRot::XYZ, 0.4, -0.9, 1.3)
}

#[test]
fn euler_angles_give_the_glam_quaternion_in_each_order() {
    let cases: Vec<Case> = ORDERS
        .iter()
        .map(|&(order, _, _)| case("fromEuler", order, &ANGLES))
        .collect();
    for (result, (order, rotation, sequence)) in run(&cases).into_iter().zip(ORDERS) {
        let expected = glam_from_euler(rotation, sequence, ANGLES);
        expect_quaternion(result, expected, order);
    }
}

#[test]
fn a_quaternion_gives_the_glam_euler_angles_in_each_order() {
    let q = turned().to_array();
    let cases: Vec<Case> = ORDERS
        .iter()
        .map(|&(order, _, _)| case("fromQuaternion", order, &q))
        .collect();
    for (result, (order, rotation, sequence)) in run(&cases).into_iter().zip(ORDERS) {
        let expected = glam_to_euler(turned(), rotation, sequence);
        expect_vector(result, expected, order);
    }
}

#[test]
fn the_default_order_is_yaw_then_pitch_then_roll() {
    let q = turned().to_array();
    let results = run(&[
        case("fromEulerDefaultOrder", "", &ANGLES),
        case("fromQuaternionDefaultOrder", "", &q),
    ]);
    let yxz = [1, 0, 2];
    let expected = glam_from_euler(EulerRot::YXZ, yxz, ANGLES);
    expect_quaternion(results[0], expected, "Euler to Quaternion");
    let expected = glam_to_euler(turned(), EulerRot::YXZ, yxz);
    expect_vector(results[1], expected, "Quaternion to Euler");
}

#[test]
fn degrees_give_the_same_rotation_as_radians() {
    let degrees = [30.0, -60.0, 45.0];
    let result = run_one(case("fromDegrees", "XYZ", &degrees));
    let radians = degrees.map(f32::to_radians);
    let expected = Quat::from_euler(EulerRot::XYZ, radians[0], radians[1], radians[2]);
    expect_quaternion(result, expected, "XYZ in degrees");
}

#[test]
fn angles_away_from_the_poles_come_back_the_same_in_each_order() {
    let cases: Vec<Case> = ORDERS
        .iter()
        .map(|&(order, _, _)| case("roundTrip", order, &ANGLES))
        .collect();
    for (result, (order, _, _)) in run(&cases).into_iter().zip(ORDERS) {
        expect_vector(result, Vec3::from_array(ANGLES), order);
    }
}

/// At a pitch of 90 degrees, the yaw and the roll turn around the same axis. Then the angles
/// keep the pitch, give all the turn to the yaw and give a roll of 0, as glam does. The angles
/// give the same rotation, but not the same angles.
#[test]
fn a_pitch_of_90_degrees_gives_the_turn_to_the_yaw() {
    let angles = [FRAC_PI_2, 0.5, 0.2];
    let yxz = [1, 0, 2];
    let q = glam_from_euler(EulerRot::YXZ, yxz, angles).to_array();
    let result = run_one(case("fromQuaternion", "YXZ", &q));

    let [pitch, yaw, roll] = [result[0], result[1], result[2]];
    assert!((pitch - FRAC_PI_2).abs() < 1e-3, "the pitch is {pitch}");
    assert!((yaw - 0.3).abs() < 1e-3, "the yaw is {yaw}");
    assert_eq!(roll, 0.0, "the roll");
    let back = glam_from_euler(EulerRot::YXZ, yxz, [pitch, yaw, roll]);
    let same_rotation = back.dot(Quat::from_array(q)).abs();
    assert!(
        same_rotation > 1.0 - 1e-6,
        "the angles give another rotation"
    );
}

#[test]
fn an_axis_and_an_angle_give_the_glam_quaternion() {
    let results = run(&[
        case("fromAxisAngle", "", &[0.0, 1.0, 0.0, 0.8]),
        case("fromAxisAngle", "", &[2.0, -1.0, 2.0, -2.5]),
    ]);
    expect_quaternion(results[0], Quat::from_rotation_y(0.8), "the up axis");
    let axis = Vec3::new(2.0, -1.0, 2.0).normalize();
    let expected = Quat::from_axis_angle(axis, -2.5);
    expect_quaternion(results[1], expected, "an axis that is not normalized");
}

#[test]
fn an_axis_with_no_length_throws() {
    let mut app = start("ZeroAxis", json!({}));
    app.step_frames(1, 1.0 / 60.0);
    let error = last_error(&app).expect("the script did not throw");
    assert!(
        error.contains(
            "Quaternion.fromAxisAngle needs an axis with a length, such as Vector3.Up. It got (0, 0, 0)."
        ),
        "the script gave another error: {error}"
    );
}

#[test]
fn a_number_that_is_not_finite_throws_at_the_call() {
    let calls = [
        (
            "new Quaternion",
            "new Quaternion needs finite numbers, such as new Quaternion(0, 0, 0, 1). It got (NaN, 0, 0, 1).",
        ),
        (
            "Quaternion.fromAxisAngle",
            "Quaternion.fromAxisAngle needs a finite angle in radians, such as Math.PI / 2. It got Infinity.",
        ),
        (
            "new Euler",
            "new Euler needs finite angles in radians, such as new Euler(0, Math.PI / 2, 0). It got (0, NaN, 0).",
        ),
    ];
    for (call, message) in calls {
        let mut app = start("WrongNumber", json!({ "call": call }));
        app.step_frames(1, 1.0 / 60.0);
        let error = last_error(&app).unwrap_or_else(|| panic!("{call} did not throw"));
        assert!(
            error.contains(message),
            "{call} gave another error: {error}"
        );
    }
}

#[test]
fn rotation_helpers_name_the_call_that_refuses_a_value() {
    for call in [
        "Euler.fromDegrees",
        "Transform3D.rotateY",
        "Quaternion.slerp",
        "Quaternion.lookRotation",
        "Transform3D.lookAt",
    ] {
        let mut app = start("WrongNumber", json!({ "call": call }));
        app.step_frames(1, 1.0 / 60.0);
        let error = last_error(&app).unwrap_or_else(|| panic!("{call} did not throw"));
        for part in ["RangeError", call, "NaN", "such as"] {
            assert!(error.contains(part), "{call}: {error}");
        }
    }
}

#[test]
fn a_look_at_direction_that_overflows_names_look_at() {
    let mut app = start(
        "WrongNumber",
        json!({ "call": "lookAt beyond finite distance" }),
    );
    app.step_frames(1, 1.0 / 60.0);
    let error = last_error(&app).expect("the script did not throw");
    assert!(error.contains("RangeError: Transform3D.lookAt"), "{error}");
}

#[test]
fn a_finite_forward_vector_keeps_its_direction_at_extreme_lengths() {
    let expected = bevy_look_to(Vec3::X, Vec3::Y);
    for exponent in [-200.0, 200.0] {
        let result = run_one(case("lookExtremeFinite", "", &[exponent]));
        expect_quaternion(result, expected, "the extreme forward vector");
    }
}

#[test]
fn rotation_and_euler_values_refuse_writes_at_runtime() {
    for call in ["write rotation", "write Euler"] {
        let mut app = start("WrongNumber", json!({ "call": call }));
        app.step_frames(1, 1.0 / 60.0);
        let error = last_error(&app).unwrap_or_else(|| panic!("{call} did not throw"));
        assert!(error.contains("TypeError"), "{call}: {error}");
    }
}

#[test]
fn a_look_rotation_turns_minus_z_to_the_forward_direction_as_bevy_does() {
    let looks: [([f32; 3], [f32; 3]); 4] = [
        ([1.0, -0.5, -2.0], [0.0, 1.0, 0.0]),
        ([3.0, 0.0, 4.0], [0.2, 1.0, 0.1]),
        ([0.0, 2.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ];
    let cases: Vec<Case> = looks
        .iter()
        .map(|(forward, up)| case("lookRotation", "", &[*forward, *up].concat()))
        .collect();
    for (result, (forward, up)) in run(&cases).into_iter().zip(looks) {
        let expected = bevy_look_to(Vec3::from_array(forward), Vec3::from_array(up));
        expect_quaternion(result, expected, &format!("forward {forward:?}, up {up:?}"));
    }

    let result = run_one(case("lookRotationDefaultUp", "", &[1.0, -0.5, -2.0]));
    let expected = bevy_look_to(Vec3::new(1.0, -0.5, -2.0), Vec3::Y);
    expect_quaternion(result, expected, "the default up");
}

#[test]
fn multiply_slerp_and_rotate_give_the_glam_values() {
    let a = turned();
    let b = Quat::from_euler(EulerRot::YXZ, -2.0, 0.6, 0.1);
    // The dot of a and -b is below 0, so slerp takes the short way to b.
    let far = -b;
    let v = Vec3::new(1.5, -2.0, 0.25);
    let [a4, b4, far4] = [a.to_array(), b.to_array(), far.to_array()];
    let results = run(&[
        case("multiply", "", &[a4, b4].concat()),
        case("slerp", "", &[&a4[..], &b4, &[0.3]].concat()),
        case("slerp", "", &[&a4[..], &far4, &[0.3]].concat()),
        case("rotate", "", &[&a4[..], &v.to_array()].concat()),
        case("identity", "", &[]),
    ]);
    expect_quaternion(results[0], a * b, "multiply");
    expect_quaternion(results[1], a.slerp(b, 0.3), "slerp");
    expect_quaternion(results[2], a.slerp(far, 0.3), "slerp the short way");
    expect_vector(results[3], a * v, "rotate");
    expect_quaternion(results[4], Quat::IDENTITY, "Quaternion.Identity");
}

#[test]
fn the_inverse_gives_the_glam_rotation_and_turns_a_vector_back() {
    let q = turned();
    let v = Vec3::new(1.5, -2.0, 0.25);
    let results = run(&[
        case("inverse", "", &q.to_array()),
        case(
            "inverseRotate",
            "",
            &[&q.to_array()[..], &v.to_array()].concat(),
        ),
    ]);
    expect_quaternion(results[0], q.inverse(), "inverse");
    expect_vector(results[1], v, "inverse rotation");
}

#[test]
fn an_inverse_of_a_quaternion_with_no_length_gives_an_error_at_the_call() {
    let mut app = start("WrongNumber", json!({ "call": "Quaternion.inverse" }));
    app.step_frames(1, 1.0 / 60.0);
    let error = last_error(&app).expect("the call must give an error");
    for part in [
        "RangeError",
        "Quaternion.inverse",
        "(0, 0, 0, 0)",
        "such as Quaternion.Identity",
    ] {
        assert!(error.contains(part), "{part}: {error}");
    }
}
