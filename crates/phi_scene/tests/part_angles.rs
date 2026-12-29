//! The angles of a part from the rest pose of its joint, in the part above, and if they are
//! outside the limits of the joint.

mod ragdoll_fixture;

use phi_core::{Quat, Transform3D, World};
use phi_scene::{part_angles, PartAngles};
use ragdoll_fixture::{full_rig, load, named, world};

fn turn(world: &mut World, bone: &str, rotation: Quat) {
    let entity = named(world, bone);
    world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .rotation = rotation;
}

/// The angles to a hundredth of a degree, and if they are outside the limits.
fn angles(world: &World, bone: &str) -> Option<(PartAngles, bool)> {
    let state = part_angles(world, named(world, bone))?;
    let near = |degrees: f32| {
        let whole = degrees.round();
        if (degrees - whole).abs() < 0.01 {
            whole + 0.0
        } else {
            degrees
        }
    };
    let angles = match state.angles {
        PartAngles::Ball { swing, twist } => PartAngles::Ball {
            swing: near(swing),
            twist: near(twist),
        },
        PartAngles::Hinge { angle } => PartAngles::Hinge { angle: near(angle) },
    };
    Some((angles, state.outside_limits))
}

fn ball(swing: f32, twist: f32) -> PartAngles {
    PartAngles::Ball { swing, twist }
}

#[test]
fn a_part_in_its_rest_pose_has_no_angle_and_a_part_with_no_joint_has_no_angles() {
    let mut world = world(true);
    load(&mut world, Some(full_rig()));
    assert_eq!(angles(&world, "Chest"), Some((ball(0.0, 0.0), false)));
    assert_eq!(
        angles(&world, "LeftArm"),
        Some((PartAngles::Hinge { angle: 0.0 }, false))
    );
    assert_eq!(angles(&world, "Hips"), None);
    assert_eq!(angles(&world, "Spine"), None, "a bone with no part");
}

#[test]
fn a_ball_gives_its_swing_and_twist_and_a_swing_past_the_limit() {
    let mut world = world(true);
    load(&mut world, Some(full_rig()));
    turn(
        &mut world,
        "Chest",
        Quat::from_rotation_x(30f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(30.0, 0.0), false)));
    turn(
        &mut world,
        "Chest",
        Quat::from_rotation_y(20f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(0.0, 20.0), false)));
    turn(
        &mut world,
        "Chest",
        Quat::from_rotation_z(-50f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(50.0, 0.0), true)));
}

#[test]
fn the_bones_between_two_parts_count() {
    let mut world = world(true);
    load(&mut world, Some(full_rig()));
    turn(
        &mut world,
        "Spine",
        Quat::from_rotation_x(45f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(45.0, 0.0), true)));
}

#[test]
fn a_hinge_gives_its_angle_around_its_axis_and_an_angle_past_a_limit() {
    let mut world = world(true);
    load(&mut world, Some(full_rig()));
    turn(
        &mut world,
        "LeftArm",
        Quat::from_rotation_z(-45f32.to_radians()),
    );
    assert_eq!(
        angles(&world, "LeftArm"),
        Some((PartAngles::Hinge { angle: -45.0 }, false))
    );
    turn(
        &mut world,
        "LeftArm",
        Quat::from_rotation_z(20f32.to_radians()),
    );
    assert_eq!(
        angles(&world, "LeftArm"),
        Some((PartAngles::Hinge { angle: 20.0 }, true))
    );
}

#[test]
fn a_ball_with_a_twist_limit_gives_a_twist_past_it() {
    let mut world = world(true);
    let twisted = ragdoll_fixture::rig_of(vec![
        ragdoll_fixture::part("Hips", None),
        ragdoll_fixture::part(
            "Chest",
            Some(serde_json::json!({ "kind": "ball", "twist_degrees": [-10, 15] })),
        ),
    ]);
    load(&mut world, Some(twisted));
    turn(
        &mut world,
        "Chest",
        Quat::from_rotation_y(12f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(0.0, 12.0), false)));
    turn(
        &mut world,
        "Chest",
        Quat::from_rotation_y(-12f32.to_radians()),
    );
    assert_eq!(angles(&world, "Chest"), Some((ball(0.0, -12.0), true)));
}
