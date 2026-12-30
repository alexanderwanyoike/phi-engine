//! The body of the joint study takes an impulse and falls on the ground.

use phi_core::{Quat, Vec3};
use serde_json::{json, Value};

use super::joint_doll::Doll;
use super::joint_panel::{at, placed};
use super::joint_scene::JointScene;

fn momentum(scene: &JointScene, doll: &Doll) -> Vec3 {
    doll.names()
        .map(|name| {
            let body = scene.body(name);
            Vec3::from_array((body.linvel() * body.mass()).to_array())
        })
        .sum()
}

#[test]
fn an_impulse_on_one_arm_turns_the_torso_and_keeps_the_momentum() {
    let doll = Doll::new();
    let mut turns = Vec::new();
    for side in [-1.0, 1.0] {
        let mut scene = JointScene::weightless(json!([doll.node()]));
        for name in doll.names() {
            let entity = scene.id(name);
            let body = scene.world.get_component_mut::<phi_scene::Body>(entity);
            let body = body.unwrap();
            body.linear_damping = 0.0;
            body.angular_damping = 0.0;
        }
        scene.step(1);
        let impulse = Vec3::new(0.0, 0.0, -30.0);
        let arm = if side < 0.0 { "LeftArm" } else { "RightArm" };
        scene.push(arm, impulse, Some(Vec3::new(side * 0.28, 1.4, 0.0)));
        scene.step(1);
        let [arm, torso] = [arm, "Spine"].map(|name| scene.body(name));
        assert!(arm.linvel().length() > 2.0 * torso.linvel().length());
        turns.push(torso.angvel().y);
        let found = momentum(&scene, &doll);
        assert!(found.abs_diff_eq(impulse, 0.01), "{found}");
        scene.step(10);
        let found = momentum(&scene, &doll);
        assert!(found.abs_diff_eq(impulse, 0.01), "{found}");
    }
    // Minus z times plus x is plus y, for the right arm.
    assert!(turns[0] < -0.1 && turns[1] > 0.1, "{turns:?}");
}

#[test]
fn the_same_fall_gives_the_same_bits() {
    let fall = || {
        let doll = Doll::new();
        let mut scene = JointScene::new(json!([floor(), doll.node()]));
        scene.push("Spine", Vec3::new(30.0, 0.0, -60.0), None);
        scene.step(120);
        let places = doll.names().map(|name| *scene.body(name).position());
        places.collect::<Vec<_>>()
    };
    assert_eq!(fall(), fall());
}

fn block(position: [f32; 3], half_extents: [f32; 3]) -> Value {
    json!({
        "transform3d": at(position),
        "body": {},
        "collider3d": {
            "shape": { "box": { "half_extents": half_extents } }, "friction": 0.7, "layers": ["world"]
        }
    })
}

/// Puts the hips in their place, pushes the body, waits until all parts sleep, and checks each joint.
#[track_caller]
fn assert_settles(hips: Value, push: Vec3, blocks: Vec<Value>) {
    let doll = Doll::new();
    let mut entities = blocks;
    let mut node = doll.node();
    node["transform3d"] = hips;
    entities.push(node);
    let mut scene = JointScene::new(Value::Array(entities));
    scene.step(1);
    let chest = scene.point("Spine", [0.0, 0.1, 0.0]);
    scene.push("Spine", push, Some(chest));
    let sleeps = |scene: &JointScene| doll.names().all(|name| scene.body(name).is_sleeping());
    let mut steps = 0;
    while !sleeps(&scene) {
        scene.step(1);
        steps += 1;
        assert!(steps < 15 * 60, "the body does not sleep");
    }
    let (past, name) = doll.past_limits(&mut scene);
    assert!(past < 1.0, "{name} is {past} degrees past its limit");
    let gap = doll.largest_gap(&scene);
    assert!(gap < 0.01, "a gap of {gap}");
}

/// The place of the hips when the feet are `height` above the ground.
fn standing(height: f32) -> Value {
    at([0.0, 1.1 + height, 0.0])
}

fn floor() -> Value {
    block([0.0, -0.5, 0.0], [20.0, 0.5, 20.0])
}

#[test]
fn the_body_settles_on_a_floor() {
    assert_settles(standing(0.05), Vec3::new(0.0, 0.0, -60.0), vec![floor()]);
    assert_settles(standing(0.05), Vec3::new(40.0, 0.0, 30.0), vec![floor()]);
}

#[test]
fn the_body_settles_against_a_wall() {
    let wall = block([0.0, 1.5, -1.0], [5.0, 1.5, 0.25]);
    assert_settles(
        standing(0.05),
        Vec3::new(0.0, 0.0, -100.0),
        vec![floor(), wall],
    );
}

#[test]
fn the_body_settles_below_a_ledge() {
    let ledge = block([0.0, 0.5, 2.0], [5.0, 0.5, 2.3]);
    assert_settles(
        standing(1.05),
        Vec3::new(0.0, 0.0, -100.0),
        vec![floor(), ledge],
    );
}

#[test]
fn the_body_settles_when_it_starts_on_its_side() {
    let turned = placed([0.0, 0.8, 0.0], Quat::from_rotation_z(1.4), [1.0; 3]);
    assert_settles(turned, Vec3::ZERO, vec![floor()]);
}
