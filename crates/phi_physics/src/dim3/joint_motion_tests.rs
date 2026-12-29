//! A joint that starts on a moving body starts with no gap and no extra speed.

use phi_core::Vec3;
use phi_scene::{Body, BodyKind, Collider3D};
use serde_json::json;

use super::joint_panel::{assert_place, at, on_a_base, panel};
use super::joint_scene::JointScene;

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

/// A part of a ragdoll is a child of a part that the clip still moves. Physics gives that part its
/// new place only in the next step, but the panel is already below it.
#[test]
fn a_panel_that_appears_below_a_part_of_a_falling_body_has_no_gap() {
    let arm = json!({
        "name": "Arm",
        "transform3d": at([1.0, 0.0, 0.0]),
        "body": { "kind": "kinematic" },
        "collider3d": { "shape": { "sphere": { "radius": 0.05 } } },
        "children": [panel(json!({ "kind": "fixed" }))]
    });
    let mut entities = on_a_base(arm);
    entities[0]["body"]["kind"] = json!("dynamic");
    let mut scene = JointScene::weightless(entities);
    let entity = scene.id("Panel");
    let body = scene.world.remove_component::<Body>(entity).unwrap();
    scene.push("Base", Vec3::Y * 0.01, None);
    scene.step(5);
    assert!(scene.body("Base").linvel().y > 1.0);
    scene.world.insert_component(entity, body);
    scene.step(1);
    // The arm follows the base one step later, and the panel follows the arm.
    for _ in 0..30 {
        scene.step(1);
        let [arm, panel] = ["Arm", "Panel"].map(|name| scene.body(name).translation());
        let gap = panel - arm;
        assert!((gap.x - 0.5).abs() + gap.y.abs() < 0.002, "{gap}");
    }
}

/// In one step, the base moves on, and the game puts the panel in its place and joins it.
#[test]
fn a_panel_that_goes_to_its_place_on_a_moving_base_has_no_gap() {
    let mut scene = JointScene::weightless(on_a_base(panel(json!({ "kind": "fixed" }))));
    scene.joint("Panel").enabled = false;
    scene.local("Panel").position = Vec3::Y * 3.0;
    for step in 0..60 {
        scene.physics.prepare_step(&mut scene.world);
        scene.local("Base").position.x += 4.0 / 60.0;
        if step == 5 {
            scene.local("Panel").position = Vec3::X * 0.5;
            scene.joint("Panel").enabled = true;
        }
        scene.physics.step(&mut scene.world);
    }
    let gap = scene.point("Panel", [0.0; 3]) - scene.point("Base", [0.5, 0.0, 0.0]);
    assert!(gap.length() < 0.002, "{gap}");
}

#[test]
fn a_base_that_starts_to_move_wakes_its_panel() {
    let mut scene = JointScene::new(on_a_base(panel(json!({
        "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10]
    }))));
    scene.step(600);
    assert!(scene.body("Panel").is_sleeping());
    for _ in 0..30 {
        scene.physics.prepare_step(&mut scene.world);
        scene.local("Base").position.y += 2.0 / 60.0;
        scene.physics.step(&mut scene.world);
    }
    assert_place(scene.point("Panel", EDGE), [0.0, 1.0, 0.0], 0.01);
}
