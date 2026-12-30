//! A `JointDrive3D` pulls a body toward a pose. The pose is in the space of the joined body for
//! an entity with a joint, and in the world for an entity with no joint.

use std::f32::consts::FRAC_PI_2;

use phi_core::{Quat, Vec3};
use phi_scene::{despawn_tree, export_scene, load_scene_into_world, JointDrive3D};
use serde_json::{json, Value};

use super::joint_panel::{assert_place, at, on_a_base, panel};
use super::joint_scene::{assert_near, JointScene};
use crate::{PhysicsCounts, PhysicsSettings};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

fn hinge() -> Value {
    json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10] })
}

/// The panel turned around the anchor at the origin of the base.
fn turned(degrees: f32) -> JointDrive3D {
    let rotation = Quat::from_rotation_z(degrees.to_radians());
    JointDrive3D {
        position: rotation * Vec3::new(0.5, 0.0, 0.0),
        rotation,
        frequency: 16.0,
        holds_weight: false,
    }
}

fn drive(scene: &mut JointScene, name: &str, drive: JointDrive3D) {
    let entity = scene.id(name);
    scene.world.insert_component(entity, drive);
}

fn a_crate() -> Value {
    json!([{
        "name": "Crate",
        "transform3d": at([0.0, 2.0, 0.0]),
        "body": { "kind": "dynamic" },
        "collider3d": { "shape": { "box": { "half_extents": [0.2, 0.2, 0.2] } } }
    }])
}

fn in_the_world(position: Vec3) -> JointDrive3D {
    JointDrive3D {
        position,
        rotation: Quat::IDENTITY,
        frequency: 16.0,
        holds_weight: false,
    }
}

#[test]
fn a_drive_turns_a_panel_to_its_pose_on_the_base() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    drive(&mut scene, "Panel", turned(-40.0));
    scene.step(120);
    assert_near(scene.angle("Panel", Vec3::Z), -40.0, 2.0);
}

#[test]
fn a_drive_with_no_joint_holds_a_body_at_its_pose_in_the_world() {
    let mut scene = JointScene::new(a_crate());
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(120);
    assert_place(scene.point("Crate", [0.0; 3]), [0.0, 2.0, 0.0], 0.005);
    drive(&mut scene, "Crate", in_the_world(Vec3::new(1.0, 2.0, 0.0)));
    scene.step(120);
    assert_place(scene.point("Crate", [0.0; 3]), [1.0, 2.0, 0.0], 0.005);
}

/// A soft drive in the world at the start pose of the crate. Under gravity its spring sags
/// g / w^2, which is 62 mm at 2 Hz.
fn soft(rotation: Quat) -> JointDrive3D {
    JointDrive3D {
        position: Vec3::new(0.0, 2.0, 0.0),
        rotation,
        frequency: 2.0,
        holds_weight: false,
    }
}

#[test]
fn a_soft_drive_in_the_world_holds_the_weight_of_its_body_also_on_its_side() {
    for rotation in [Quat::IDENTITY, Quat::from_rotation_x(FRAC_PI_2)] {
        let mut scene = JointScene::new(a_crate());
        drive(&mut scene, "Crate", soft(rotation));
        scene.step(240);
        assert_place(scene.point("Crate", [0.0; 3]), [0.0, 2.0, 0.0], 0.005);
    }
}

#[test]
fn a_soft_drive_in_the_world_follows_a_change_of_gravity() {
    let mut scene = JointScene::new(a_crate());
    drive(&mut scene, "Crate", soft(Quat::IDENTITY));
    scene.step(240);
    assert_place(scene.point("Crate", [0.0; 3]), [0.0, 2.0, 0.0], 0.005);
    scene.world.resource_or_default::<PhysicsSettings>().gravity = Vec3::ZERO;
    scene.step(240);
    assert_place(scene.point("Crate", [0.0; 3]), [0.0, 2.0, 0.0], 0.005);
}

#[test]
fn a_drive_that_goes_removes_its_joint_and_its_hidden_body() {
    let mut scene = JointScene::new(a_crate());
    let id = scene.id("Crate");
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(2);
    assert_eq!(scene.physics.rapier.bodies.len(), 2);
    assert_eq!(scene.rapier_joints().len(), 1);
    scene.world.remove_component::<JointDrive3D>(id);
    scene.step(1);
    assert_eq!(scene.physics.rapier.bodies.len(), 1);
    assert!(scene.rapier_joints().is_empty());

    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(2);
    despawn_tree(&mut scene.world, id);
    scene.step(1);
    assert_eq!(scene.physics.rapier.bodies.len(), 0);
    assert!(scene.rapier_joints().is_empty());
}

#[test]
fn a_drive_with_the_same_bits_lets_the_panel_sleep_and_a_new_pose_wakes_it() {
    let mut scene = JointScene::weightless(on_a_base(panel(hinge())));
    drive(&mut scene, "Panel", turned(0.0));
    scene.step(600);
    for _ in 0..60 {
        drive(&mut scene, "Panel", turned(0.0));
        scene.step(1);
        assert!(scene.body("Panel").is_sleeping());
    }
    drive(&mut scene, "Panel", turned(-20.0));
    scene.step(1);
    assert!(!scene.body("Panel").is_sleeping());
}

#[test]
fn a_new_drive_of_another_body_lets_a_turned_panel_sleep_on() {
    let mut entities = on_a_base(panel(hinge()));
    entities
        .as_array_mut()
        .unwrap()
        .extend(a_crate().as_array().unwrap().clone());
    let mut scene = JointScene::weightless(entities);
    drive(&mut scene, "Panel", turned(-40.0));
    scene.step(600);
    assert!(scene.body("Panel").is_sleeping());
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    for _ in 0..60 {
        scene.step(1);
        assert!(scene.body("Panel").is_sleeping());
    }
}

#[test]
fn a_drive_on_a_body_with_no_mass_makes_no_joint() {
    let mut entities = a_crate();
    entities[0]["collider3d"]["density"] = json!(0);
    let mut scene = JointScene::new(entities);
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(2);
    assert!(scene.rapier_joints().is_empty());
}

#[test]
fn a_crate_held_with_the_same_bits_sleeps() {
    let mut scene = JointScene::new(a_crate());
    for _ in 0..600 {
        drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
        scene.step(1);
    }
    assert!(scene.body("Crate").is_sleeping());
}

#[test]
fn a_crate_held_with_a_turn_away_from_the_origin_sleeps() {
    let mut scene = JointScene::new(a_crate());
    let held = JointDrive3D {
        rotation: Quat::from_rotation_y(2.8) * Quat::from_rotation_x(0.4),
        ..in_the_world(Vec3::new(3.7, 2.0, -41.3))
    };
    drive(&mut scene, "Crate", held);
    scene.step(600);
    assert!(scene.body("Crate").is_sleeping());
}

#[test]
fn a_drive_past_a_limit_of_the_joint_widens_the_limit() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    drive(&mut scene, "Panel", turned(-80.0));
    scene.step(120);
    assert_near(scene.angle("Panel", Vec3::Z), -80.0, 2.0);
}

#[test]
fn the_locked_axes_of_a_driven_joint_move_with_the_drive() {
    let mut scene = JointScene::weightless(on_a_base(panel(hinge())));
    let raised = JointDrive3D {
        position: Vec3::new(0.5, 0.1, 0.0),
        ..turned(0.0)
    };
    drive(&mut scene, "Panel", raised);
    scene.step(60);
    assert_place(scene.point("Panel", [0.0; 3]), [0.5, 0.1, 0.0], 0.002);
}

#[test]
fn a_drive_that_goes_locks_the_joint_on_the_pose_of_this_moment() {
    let mut scene = JointScene::weightless(on_a_base(panel(hinge())));
    let raised = JointDrive3D {
        position: Vec3::new(0.5, 0.1, 0.0),
        ..turned(-30.0)
    };
    drive(&mut scene, "Panel", raised);
    scene.step(120);
    let (place, angle) = (
        scene.point("Panel", [0.0; 3]),
        scene.angle("Panel", Vec3::Z),
    );
    let id = scene.id("Panel");
    scene.world.remove_component::<JointDrive3D>(id);
    scene.step(60);
    assert_place(scene.point("Panel", [0.0; 3]), place.to_array(), 0.002);
    assert_near(scene.angle("Panel", Vec3::Z), angle, 0.5);
}

#[test]
fn the_counts_give_the_bodies_the_colliders_and_the_joints_with_the_hidden_body_of_a_drive() {
    let mut scene = JointScene::new(a_crate());
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(2);
    let counts = PhysicsCounts {
        bodies: 2,
        colliders: 1,
        joints: 1,
    };
    assert_eq!(scene.physics.counts(), counts);
}

#[test]
fn a_scene_load_removes_the_drives_and_their_hidden_bodies() {
    let mut scene = JointScene::new(a_crate());
    let file = export_scene(&scene.world).unwrap();
    drive(&mut scene, "Crate", in_the_world(Vec3::new(0.0, 2.0, 0.0)));
    scene.step(2);
    load_scene_into_world(&mut scene.world, &file).unwrap();
    scene.step(1);
    assert_eq!(scene.physics.rapier.bodies.len(), 1);
    assert!(scene.rapier_joints().is_empty());
}

#[test]
fn a_drive_past_the_twist_limit_of_a_ball_widens_the_limit() {
    let twist =
        json!({ "kind": "ball", "axis": [1, 0, 0], "anchor": EDGE, "twist_degrees": [-10, 10] });
    let mut scene = JointScene::weightless(on_a_base(panel(twist)));
    let rotation = Quat::from_rotation_x(40_f32.to_radians());
    drive(
        &mut scene,
        "Panel",
        JointDrive3D {
            position: Vec3::new(0.5, 0.0, 0.0),
            rotation,
            frequency: 16.0,
            holds_weight: false,
        },
    );
    scene.step(120);
    assert_near(scene.angle("Panel", Vec3::X), 40.0, 2.0);
}
