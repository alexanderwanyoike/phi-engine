//! A teleport takes the bodies that are joined to the teleported body, with no speed.

use phi_core::{Quat, Vec3};
use phi_scene::{
    set_parent, InterpolatedPose3D, Joint, JointKind, KeepTransform, PhysicsTeleport3D,
};
use serde_json::{json, Value};

use super::joint_panel::{at, on_a_base};
use super::joint_scene::{assert_near, JointScene};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

/// A dynamic box with its left edge at the origin of its parent, and `children` below it.
fn panel(name: &str, joint: Value, children: Value) -> Value {
    json!({
        "name": name,
        "transform3d": at([0.5, 0.0, 0.0]),
        "body": { "kind": "dynamic", "linear_damping": 0.4, "angular_damping": 1.7 },
        "collider3d": { "shape": { "box": { "half_extents": [0.4, 0.05, 0.1] } }, "density": 100 },
        "joint": joint,
        "children": children
    })
}

fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE })
}

/// A drone with a chain of two panels, which swing after a push.
fn swinging(outer_joint: Value) -> JointScene {
    let outer = panel("Outer", outer_joint, json!([]));
    swing(JointScene::weightless(on_a_base(panel(
        "Inner",
        hinge(),
        json!([outer]),
    ))))
}

fn swing(mut scene: JointScene) -> JointScene {
    scene.step(2);
    scene.push("Outer", Vec3::new(0.0, 3.0, 0.0), None);
    scene.step(10);
    assert!(scene.speed("Outer") > 0.1, "the panels do not swing");
    scene
}

/// `Physics.resetPhysicsInterpolation()` of the drone at a new place.
fn teleport(scene: &mut JointScene) -> Vec3 {
    teleport_body(scene, "Base")
}

fn teleport_body(scene: &mut JointScene, name: &str) -> Vec3 {
    let place = Vec3::new(40.0, -3.0, 7.0);
    let base = scene.id(name);
    let local = scene.local(name);
    local.position = place;
    local.rotation = Quat::from_rotation_y(1.1);
    scene.world.insert_component(base, PhysicsTeleport3D);
    place
}

#[test]
fn a_teleport_of_a_drone_takes_its_chain_of_panels_with_no_speed() {
    check_chain_teleport(swinging(hinge()));
}

/// The outer panel comes first in the world, so the physics syncs it before the bodies that it
/// joins. A scene file refuses a joint on a root, so the test joins it after the load.
#[test]
fn a_teleport_takes_a_chain_whose_last_panel_comes_first() {
    let mut outer = panel("Outer", Value::Null, json!([]));
    outer["transform3d"] = at([1.0, 0.0, 0.0]);
    outer.as_object_mut().unwrap().remove("joint");
    let mut entities = on_a_base(panel("Inner", hinge(), json!([])));
    entities.as_array_mut().unwrap().insert(0, outer);
    let mut scene = JointScene::weightless(entities);
    let (outer, inner) = (scene.id("Outer"), scene.id("Inner"));
    assert!(outer.index < inner.index);
    set_parent(&mut scene.world, outer, Some(inner), KeepTransform::World).unwrap();
    scene.world.insert_component(
        outer,
        Joint {
            enabled: true,
            anchor: Vec3::from(EDGE),
            kind: JointKind::Hinge {
                axis: Vec3::Z,
                limits_degrees: None,
            },
        },
    );
    check_chain_teleport(swing(scene));
}

fn check_chain_teleport(mut scene: JointScene) {
    let inner_edge = scene.point("Inner", EDGE);
    let outer_edge = scene.point("Outer", EDGE);
    let gap = outer_edge - inner_edge;
    let place = teleport(&mut scene);
    scene.step(1);
    for name in ["Inner", "Outer"] {
        assert_near(scene.speed(name), 0.0, 1.0e-3);
    }
    assert!(scene.point("Inner", EDGE).abs_diff_eq(place, 1.0e-3));
    let turned = Quat::from_rotation_y(1.1) * gap;
    let found = scene.point("Outer", EDGE) - scene.point("Inner", EDGE);
    assert!(found.abs_diff_eq(turned, 1.0e-3), "{found} {turned}");
}

/// A broken joint does not join the outer panel, so it stays where it is.
#[test]
fn a_teleport_of_a_drone_leaves_a_panel_with_a_broken_joint() {
    let mut broken = hinge();
    broken["enabled"] = json!(false);
    let mut scene = swinging(broken);
    let outer = scene.point("Outer", [0.0; 3]);
    teleport(&mut scene);
    scene.step(1);
    assert!(scene.speed("Outer") > 0.1);
    assert!(scene.point("Outer", [0.0; 3]).distance(outer) < 0.5);
}

/// The teleported body is dynamic itself, as the chest of a ragdoll is.
#[test]
fn a_teleport_of_a_dynamic_body_takes_its_joined_panel() {
    let drone = json!([{
        "name": "Drone",
        "transform3d": at([0.0; 3]),
        "body": { "kind": "dynamic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.05 } }, "density": 100 },
        "children": [panel("Inner", hinge(), json!([]))]
    }]);
    let mut scene = JointScene::weightless(drone);
    scene.step(2);
    scene.push("Inner", Vec3::new(0.0, 3.0, 0.0), None);
    scene.step(10);
    assert!(scene.speed("Inner") > 0.1, "the panel does not swing");
    let place = teleport_body(&mut scene, "Drone");
    scene.step(1);
    for name in ["Drone", "Inner"] {
        assert_near(scene.speed(name), 0.0, 1.0e-3);
    }
    assert!(scene.point("Inner", EDGE).abs_diff_eq(place, 1.0e-3));
}

/// A kinematic arm between the drone and the panel goes with the drone, so the panel goes too.
#[test]
fn a_teleport_takes_a_panel_on_a_kinematic_arm_of_the_drone() {
    let arm = json!({
        "name": "Arm",
        "transform3d": at([0.3, 0.0, 0.0]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.05 } } },
        "children": [panel("Inner", hinge(), json!([]))]
    });
    let mut scene = JointScene::weightless(on_a_base(arm));
    scene.step(2);
    scene.push("Inner", Vec3::new(0.0, 3.0, 0.0), None);
    scene.step(10);
    assert!(scene.speed("Inner") > 0.1, "the panel does not swing");
    teleport(&mut scene);
    scene.step(1);
    assert_near(scene.speed("Inner"), 0.0, 1.0e-3);
    let arm = scene.point("Arm", [0.0; 3]);
    assert!(scene.point("Inner", EDGE).abs_diff_eq(arm, 1.0e-3));
}

fn holder() -> Value {
    json!({
        "name": "Holder",
        "transform3d": at([0.3, 0.0, 0.0]),
        "character_body": {},
        "collider3d": { "shape": { "sphere": { "radius": 0.05 } } },
        "children": [panel("Inner", hinge(), json!([]))]
    })
}

/// A character does not go with its parent, so the panel on it stays too.
#[test]
fn a_teleport_leaves_a_panel_on_a_character_below_the_drone() {
    let mut scene = JointScene::weightless(on_a_base(holder()));
    scene.step(2);
    let holder = scene.point("Holder", [0.0; 3]);
    teleport(&mut scene);
    scene.step(1);
    let edge = scene.point("Inner", EDGE);
    assert!(edge.distance(holder) < 1.0e-2, "{edge} {holder}");
}

/// The place of the panel in the character does not change, so its pose history goes on.
#[test]
fn a_panel_on_a_character_that_stays_keeps_its_pose_history_at_a_teleport() {
    let mut scene = JointScene::weightless(on_a_base(holder()));
    scene.step(2);
    scene.push("Inner", Vec3::new(0.0, 3.0, 0.0), None);
    scene.step(10);
    assert!(scene.speed("Inner") > 0.1, "the panel does not swing");
    teleport(&mut scene);
    scene.step(1);
    let inner = scene.id("Inner");
    let history = scene.world.get_component::<InterpolatedPose3D>(inner);
    let history = history.copied().unwrap();
    let swing = history
        .current_rotation
        .angle_between(history.previous_rotation);
    assert!(swing > 1.0e-3, "the history starts again");
}
