//! A part of a physics rig never touches the nearest body above its model.

use phi_core::Entity;
use phi_scene::{set_parent, KeepTransform, RigPart};
use serde_json::json;

use super::dim::rapier::pipeline::ActiveHooks;
use super::joint_panel::at;
use super::joint_scene::JointScene;

fn holder(name: &str, x: f32, children: serde_json::Value) -> serde_json::Value {
    json!({
        "name": name,
        "transform3d": at([x, 0.0, 0.0]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.5 } } },
        "children": children
    })
}

/// `Hero` holds the model `Model`, with its part `Hips`. `Other` holds nothing.
fn scene() -> JointScene {
    let hips = json!({
        "name": "Hips",
        "transform3d": at([0.0, 0.5, 0.0]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.2 } } }
    });
    let model = json!({ "name": "Model", "transform3d": at([0.0; 3]), "children": [hips] });
    let mut scene = JointScene::weightless(json!([
        holder("Hero", 0.0, json!([model])),
        holder("Other", 5.0, json!([]))
    ]));
    let model = scene.id("Model");
    let hips = scene.id("Hips");
    scene
        .world
        .insert_component(hips, RigPart { model, mass: 1.0 });
    scene
}

fn hooked(scene: &JointScene, entity: Entity) -> bool {
    let body = scene.physics.body(entity).unwrap();
    body.colliders().iter().all(|&collider| {
        let hooks = scene.physics.rapier.colliders[collider].active_hooks();
        hooks.contains(ActiveHooks::FILTER_CONTACT_PAIRS)
    })
}

#[test]
fn a_part_and_the_body_above_its_model_are_a_pair_that_follows_the_model() {
    let mut scene = scene();
    let [hero, other, hips] = ["Hero", "Other", "Hips"].map(|name| scene.id(name));
    scene.step(1);
    assert_eq!(
        [hero, other, hips].map(|entity| hooked(&scene, entity)),
        [true, false, true]
    );

    let model = scene.id("Model");
    set_parent(&mut scene.world, model, Some(other), KeepTransform::World).unwrap();
    scene.step(1);
    assert_eq!(
        [hero, other, hips].map(|entity| hooked(&scene, entity)),
        [false, true, true]
    );

    set_parent(&mut scene.world, model, None, KeepTransform::World).unwrap();
    scene.step(1);
    assert_eq!(
        [hero, other, hips].map(|entity| hooked(&scene, entity)),
        [false, false, false]
    );
}
