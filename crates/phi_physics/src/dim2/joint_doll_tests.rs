//! A sprite ragdoll goes down eight steps.

use std::collections::HashSet;

use phi_core::{Entity, Vec2};
use serde_json::{json, Value};

use super::joint_doll::Doll;
use super::joint_panel::at;
use super::joint_scene::JointScene;

const STEPS: usize = 8;

fn block(position: Vec2, half_extents: Vec2) -> Value {
    json!({
        "transform2d": at(position),
        "body": {},
        "collider2d": {
            "shape": { "rectangle": { "half_extents": half_extents } },
            "friction": 0.4,
            "layers": ["world"]
        }
    })
}

/// Eight steps down to the right. The surface at the start is at 0.
fn stairs(step: Vec2) -> Vec<Value> {
    let half = Vec2::splat(10.0);
    let down = |index: usize| Vec2::new(step.x, -step.y) * index as f32;
    let mut blocks: Vec<_> = (0..STEPS)
        .map(|index| block(Vec2::X * 0.4 + down(index) - half, half))
        .collect();
    let floor = Vec2::Y * (down(STEPS).y - half.y);
    blocks.push(block(floor, Vec2::new(40.0, half.y)));
    blocks
}

/// The static blocks that a part of the body touches now.
fn touched_blocks(scene: &JointScene) -> impl Iterator<Item = Entity> + '_ {
    let rapier = &scene.physics.rapier;
    let pairs = rapier.narrow_phase.contact_pairs();
    let touching = pairs.filter(|pair| pair.has_any_active_contact());
    let bodies = touching.flat_map(|pair| {
        [pair.collider1, pair.collider2].map(|part| rapier.colliders[part].parent().unwrap())
    });
    let blocks = bodies
        .map(|handle| &rapier.bodies[handle])
        .filter(|body| !body.is_dynamic());
    blocks.map(|body| Entity::from_u64(body.user_data as u64))
}

fn pushed_down(step: Vec2, push: f32) -> (Doll, JointScene) {
    let doll = Doll::new();
    let mut entities = stairs(step);
    entities.push(doll.node());
    let mut scene = JointScene::new(Value::Array(entities));
    scene.step(1);
    scene.push("Torso", Vec2::X * push, Some(Vec2::new(0.0, 1.4)));
    (doll, scene)
}

/// Twelve falls, because each one is chaotic. The limbs lie below the heavy torso.
#[test]
fn a_sprite_body_sleeps_on_the_steps_with_each_hinge_in_its_limits() {
    let mut faults = Vec::new();
    for step in [0.3, 0.35, 0.4].map(|x| [0.2, 0.25].map(|y| Vec2::new(x, y))) {
        for (step, push) in step
            .map(|step| [150.0, 200.0].map(|push| (step, push)))
            .concat()
        {
            let (doll, mut scene) = pushed_down(step, push);
            let sleeps =
                |scene: &JointScene| doll.names().all(|name| scene.body(name).is_sleeping());
            let mut steps = 0;
            while !sleeps(&scene) && steps < 15 * 60 {
                scene.step(1);
                steps += 1;
            }
            let (past, name) = doll.past_limits(&mut scene);
            let gap = doll.largest_gap(&scene);
            if !sleeps(&scene) || past > 1.0 || gap > 0.01 {
                faults.push(format!(
                    "{step} with {push}: {name} is {past} degrees past its limit, with a gap of \
                     {gap} after {steps} steps"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A slow fall, in which the body touches each step.
#[test]
fn a_sprite_body_goes_down_eight_steps_and_sleeps_with_each_hinge_in_its_limits() {
    let step = Vec2::new(0.5, 0.4);
    let (doll, mut scene) = pushed_down(step, 100.0);
    let mut touched = HashSet::new();
    for _ in 0..600 {
        scene.step(1);
        touched.extend(touched_blocks(&scene));
    }
    assert_eq!(touched.len(), STEPS + 1, "the steps and the floor");
    let last_edge = 0.4 + step.x * (STEPS - 1) as f32;
    for name in doll.names() {
        let place = scene.point(name, [0.0; 2]);
        assert!(
            place.x > last_edge && scene.body(name).is_sleeping(),
            "{name} is at {place}"
        );
    }
    let (past, name) = doll.past_limits(&mut scene);
    assert!(past < 1.0, "{name} is {past} degrees past its limit");
}

#[test]
fn the_same_fall_gives_the_same_bits() {
    let places = || {
        let (doll, mut scene) = pushed_down(Vec2::new(0.35, 0.25), 200.0);
        scene.step(120);
        let places = doll.names().map(|name| *scene.body(name).position());
        places.collect::<Vec<_>>()
    };
    assert_eq!(places(), places());
}
