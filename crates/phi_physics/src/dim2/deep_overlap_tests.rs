//! Bodies that start deep inside each other come out and rest. They do not fly away.

use phi_core::Vec2;
use serde_json::{json, Value};

use super::joint_panel::at;
use super::joint_scene::JointScene;

fn floor() -> Value {
    json!({
        "transform2d": at(Vec2::NEG_Y * 10.0),
        "body": {},
        "collider2d": { "shape": { "rectangle": { "half_extents": [40, 10] } } }
    })
}

fn square(name: &str, position: Vec2, half: f32) -> Value {
    json!({
        "name": name,
        "transform2d": at(position),
        "body": { "kind": "dynamic" },
        "collider2d": { "shape": { "rectangle": { "half_extents": [half, half] } } }
    })
}

/// Steps until all bodies sleep, and gives their highest place on the way.
fn settle(scene: &mut JointScene, names: &[&str]) -> f32 {
    let mut highest = f32::MIN;
    for _ in 0..240 {
        scene.step(1);
        for name in names {
            highest = highest.max(scene.body(name).translation().y);
        }
    }
    for name in names {
        assert!(scene.body(name).is_sleeping(), "{name} is awake");
    }
    highest
}

#[test]
fn a_small_crate_deep_in_the_floor_comes_out_and_rests_on_it() {
    let crate_in_floor = square("Crate", Vec2::NEG_Y, 0.15);
    let mut scene = JointScene::new(json!([floor(), crate_in_floor]));
    let highest = settle(&mut scene, &["Crate"]);
    let rest = scene.body("Crate").translation();
    assert!(
        (rest.y - 0.15).abs() < 0.001 && rest.x.abs() < 0.5,
        "{rest}"
    );
    assert!(highest < 0.16, "the crate went up to {highest}");
}

#[test]
fn two_boxes_half_inside_each_other_go_apart_on_the_floor() {
    let boxes =
        [("Left", 0.0), ("Right", 0.5)].map(|(name, x)| square(name, Vec2::new(x, 0.5), 0.5));
    let mut scene = JointScene::new(json!([floor(), boxes[0], boxes[1]]));
    let highest = settle(&mut scene, &["Left", "Right"]);
    let gap = scene.body("Right").translation().x - scene.body("Left").translation().x;
    assert!((0.99..1.1).contains(&gap), "the boxes are {gap} apart");
    assert!(highest < 0.51, "a box went up to {highest}");
}
