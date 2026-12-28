//! Joined bodies do not stop each other, also when they are fast.

use phi_core::Vec3;
use phi_scene::CharacterBody;
use serde_json::json;

use super::character_move::CharacterMove;
use super::character_scene::FIXED_DT;
use super::joint_scene::{assert_near, at, on_a_base, panel, JointScene};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

/// Rapier sweeps a fast body against the fixed bodies, and a body with `ccd` against all bodies.
/// This sweep does not look at the joints. The post is in the way of the end of the panel.
#[test]
fn a_fast_panel_goes_through_the_body_that_it_is_joined_to() {
    for (kind, ccd) in [("static", false), ("static", true), ("kinematic", true)] {
        let joint = json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE });
        let mut entities = on_a_base(panel(joint));
        entities[0]["body"]["kind"] = json!(kind);
        entities[0]["collider3d"] = json!({
            "shape": { "box": { "half_extents": [0.05, 0.5, 0.5] } }, "offset": [0.0, 0.8, 0.0]
        });
        entities[0]["children"][0]["body"] = json!({ "kind": "dynamic", "ccd": ccd });
        let mut scene = JointScene::weightless(entities);
        scene.step(1);
        let end = scene.point("Panel", [0.4, 0.0, 0.0]);
        scene.push("Panel", Vec3::Y * 40.0, Some(end));
        scene.step(1);
        let speed = scene.body("Panel").angvel().z;
        assert!(speed > 20.0, "{speed}");
        let start = scene.angle("Panel", Vec3::Z);
        scene.step(4);
        let turn = (scene.angle("Panel", Vec3::Z) - start).rem_euclid(360.0);
        let expected = (speed * 4.0 * FIXED_DT).to_degrees().rem_euclid(360.0);
        assert_near(turn, expected, 3.0);
    }
}

/// The panel hangs in front of the character and touches it.
#[test]
fn a_character_walks_with_a_dynamic_panel_in_front_of_it() {
    let mut entities = on_a_base(panel(json!({ "kind": "fixed" })));
    let character = entities[0].as_object_mut().unwrap();
    character.remove("body");
    character.insert("character_body".to_owned(), json!({}));
    character.insert(
        "collider3d".to_owned(),
        json!({ "shape": { "box": { "half_extents": [0.25, 0.5, 0.25] } } }),
    );
    character["children"][0]["transform3d"] = at([0.6, 0.0, 0.0]);
    let mut scene = JointScene::new(entities);
    let entity = scene.id("Base");
    for _ in 0..60 {
        scene.physics.prepare_step(&mut scene.world);
        let transform = *scene.local("Base");
        let request = CharacterMove {
            entity,
            position: transform.position,
            rotation: transform.rotation,
            velocity: Vec3::X * 3.0,
            settings: CharacterBody::default(),
            fixed_dt: FIXED_DT,
        };
        let movement = scene.physics.move_and_slide(&request).unwrap();
        scene.local("Base").position = movement.position;
        scene.physics.step(&mut scene.world);
    }
    assert_near(scene.local("Base").position.x, 3.0, 0.001);
    let gap = scene.point("Panel", [0.0; 3]) - scene.point("Base", [0.6, 0.0, 0.0]);
    assert!(gap.length() < 0.01, "{gap}");
}
