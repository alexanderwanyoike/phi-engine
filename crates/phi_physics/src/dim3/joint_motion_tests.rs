//! A joint that starts on a moving body starts with no gap and no extra speed.

use phi_core::Vec3;
use phi_scene::{Body, BodyKind, Collider3D};
use serde_json::json;

use super::joint_scene::{assert_place, on_a_base, panel, JointScene};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

/// The panel appears between two steps, and the base moves on in the same frame.
#[test]
fn a_panel_that_appears_on_a_moving_base_has_no_gap() {
    let mut scene = JointScene::weightless(on_a_base(panel(json!({ "kind": "fixed" }))));
    let entity = scene.id("Panel");
    let body = scene.world.remove_component::<Body>(entity).unwrap();
    let collider = scene.world.remove_component::<Collider3D>(entity).unwrap();
    let move_on = |scene: &mut JointScene, add: bool| {
        scene.physics.prepare_step(&mut scene.world);
        scene.local("Base").position.x += 4.0 / 60.0;
        if add {
            scene.world.insert_component(entity, body);
            scene.world.insert_component(entity, collider.clone());
        }
        scene.physics.step(&mut scene.world);
    };
    for _ in 0..5 {
        move_on(&mut scene, false);
    }
    move_on(&mut scene, true);
    for _ in 0..60 {
        move_on(&mut scene, false);
    }
    let gap = scene.point("Panel", [0.0; 3]) - scene.point("Base", [0.5, 0.0, 0.0]);
    assert!(gap.length() < 0.002, "{gap}");
}

/// The panel keeps the velocity that it had as a kinematic body (docs/ARCHITECTURE.md, "release").
#[test]
fn a_released_panel_starts_with_the_velocity_of_the_drone() {
    for joint in [
        json!({ "kind": "fixed" }),
        json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10] }),
    ] {
        let mut scene = JointScene::weightless(on_a_base(panel(joint)));
        let entity = scene.id("Panel");
        let mut body = *scene.world.get_component::<Body>(entity).unwrap();
        body.linear_damping = 0.0;
        body.angular_damping = 0.0;
        let mut step = |scene: &mut JointScene, kind| {
            scene.physics.prepare_step(&mut scene.world);
            scene.local("Base").position.x += 4.0 / 60.0;
            body.kind = kind;
            scene.world.insert_component(entity, body);
            scene.physics.step(&mut scene.world);
        };
        for _ in 0..5 {
            step(&mut scene, BodyKind::Kinematic);
        }
        for _ in 0..30 {
            step(&mut scene, BodyKind::Dynamic);
            let body = scene.body("Panel");
            assert_place(
                Vec3::from_array(body.linvel().to_array()),
                [4.0, 0.0, 0.0],
                0.005,
            );
            assert!(body.angvel().length() < 0.005, "{:?}", body.angvel());
        }
        assert_eq!(scene.rapier_joints().len(), 1);
    }
}
