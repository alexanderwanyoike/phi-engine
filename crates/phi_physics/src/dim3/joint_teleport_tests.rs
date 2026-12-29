//! A teleport takes the bodies that are joined to the teleported body, with no speed.

use phi_core::{Quat, Vec3};
use phi_scene::PhysicsTeleport3D;
use serde_json::{json, Value};

use super::joint_scene::{assert_near, at, on_a_base, JointScene};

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
    let mut scene = JointScene::weightless(on_a_base(panel("Inner", hinge(), json!([outer]))));
    scene.step(2);
    scene.push("Outer", Vec3::new(0.0, 3.0, 0.0), None);
    scene.step(10);
    assert!(scene.speed("Outer") > 0.1, "the panels do not swing");
    scene
}

/// `Physics.resetPhysicsInterpolation()` of the drone at a new place.
fn teleport(scene: &mut JointScene) -> Vec3 {
    let place = Vec3::new(40.0, -3.0, 7.0);
    let base = scene.id("Base");
    let local = scene.local("Base");
    local.position = place;
    local.rotation = Quat::from_rotation_y(1.1);
    scene.world.insert_component(base, PhysicsTeleport3D);
    place
}

#[test]
fn a_teleport_of_a_drone_takes_its_chain_of_panels_with_no_speed() {
    let mut scene = swinging(hinge());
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
