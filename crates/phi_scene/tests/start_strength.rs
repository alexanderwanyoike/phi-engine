//! `StartRagdoll` with `strength` makes the started parts powered, so they drive toward the clip.

mod ragdoll_fixture;

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{apply_scene_command, drive_pose, BlendBack, BodyKind, PoweredPart, SceneCommand};
use ragdoll_fixture::{clip_pose, command, full_rig, kind, load, named, start, world, PARTS};
use serde_json::json;

fn start_with(world: &mut World, model: Entity, strength: f32) -> Result<(), String> {
    command(
        world,
        model,
        json!({ "type": "start_ragdoll", "strength": strength }),
    )
}

fn powered(world: &World, bone: &str) -> Option<PoweredPart> {
    world
        .get_component::<PoweredPart>(named(world, bone))
        .copied()
}

/// Moves a started part as a physics step does.
fn move_part(world: &mut World, bone: &str) {
    let part = named(world, bone);
    let mut pose = *world.get_component::<Transform3D>(part).unwrap();
    pose.position += Vec3::new(0.03, -0.02, 0.01);
    pose.rotation = Quat::from_rotation_z(0.4) * pose.rotation;
    world.insert_component(part, pose);
}

fn assert_near(found: (Vec3, Quat), wanted: (Vec3, Quat), bone: &str) {
    assert!(
        found.0.distance(wanted.0) < 1e-5,
        "{bone}: {found:?} is not {wanted:?}"
    );
    assert!(
        found.1.angle_between(wanted.1) < 1e-3,
        "{bone}: {found:?} is not {wanted:?}"
    );
}

#[test]
fn a_start_with_a_strength_powers_each_started_part_with_no_difference_to_the_clip() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    assert_eq!(start_with(&mut world, model, 0.6), Ok(()));
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Dynamic), "{bone}");
        assert_eq!(
            powered(&world, bone),
            Some(PoweredPart {
                strength: 0.6,
                offset: None
            }),
            "{bone}"
        );
    }
}

#[test]
fn a_start_with_no_strength_is_limp() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    start_with(&mut world, model, 0.0).unwrap();
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Dynamic), "{bone}");
        assert_eq!(powered(&world, bone), None, "{bone}");
    }
    let command = SceneCommand::StartRagdoll {
        id: 7,
        from: None,
        strength: 0.0,
    };
    assert_eq!(
        serde_json::to_value(&command).unwrap(),
        json!({ "type": "start_ragdoll", "id": 7 })
    );
}

#[test]
fn a_start_needs_a_finite_strength_from_zero_to_one() {
    for strength in [1.5, -0.1, f32::NAN, f32::INFINITY] {
        let mut world = world(true);
        let model = load(&mut world, Some(full_rig()));
        let command = SceneCommand::StartRagdoll {
            id: model.to_u64(),
            from: None,
            strength,
        };
        assert_eq!(
            apply_scene_command(&mut world, command)
                .map(|_| ())
                .map_err(|error| error.to_string()),
            Err(format!(
                "StartRagdoll needs a finite strength from 0 to 1. It got {strength}."
            ))
        );
        for bone in PARTS {
            assert_eq!(kind(&world, bone), Some(BodyKind::Kinematic), "{bone}");
            assert_eq!(clip_pose(&world, bone), None, "{bone}");
        }
    }
}

#[test]
fn a_second_start_sets_the_new_strength_of_all_started_parts() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    let start_from = |world: &mut World, bone: &str, strength: f32| {
        command(
            world,
            model,
            json!({ "type": "start_ragdoll", "from": bone, "strength": strength }),
        )
        .unwrap();
    };
    start_from(&mut world, "Chest", 0.5);
    start_from(&mut world, "LeftArm", 0.25);
    for bone in ["Chest", "LeftArm"] {
        assert_eq!(
            powered(&world, bone).map(|part| part.strength),
            Some(0.25),
            "{bone}"
        );
    }
    assert_eq!(powered(&world, "Hips"), None);
    start_from(&mut world, "LeftArm", 0.0);
    for bone in ["Chest", "LeftArm"] {
        assert_eq!(kind(&world, bone), Some(BodyKind::Dynamic), "{bone}");
        assert_eq!(powered(&world, bone), None, "{bone}");
    }
}

#[test]
fn a_powered_start_of_a_limp_part_records_its_difference_to_the_clip() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    for bone in PARTS {
        move_part(&mut world, bone);
    }
    start_with(&mut world, model, 1.0).unwrap();
    for bone in PARTS {
        let part = named(&world, bone);
        let offset = powered(&world, bone).unwrap().offset.unwrap();
        assert_eq!(offset.elapsed, 0.0, "{bone}");
        let clip = clip_pose(&world, bone).unwrap().0;
        let now = *world.get_component::<Transform3D>(part).unwrap();
        assert_near(
            offset.apply(drive_pose(&world, part, &clip).unwrap()),
            drive_pose(&world, part, &now).unwrap(),
            bone,
        );
    }
}

#[test]
fn a_second_powered_start_keeps_the_difference_and_its_time() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    move_part(&mut world, "LeftArm");
    start_with(&mut world, model, 1.0).unwrap();
    let arm = named(&world, "LeftArm");
    world
        .get_component_mut::<PoweredPart>(arm)
        .unwrap()
        .offset
        .as_mut()
        .unwrap()
        .elapsed = 0.1;
    let first = powered(&world, "LeftArm").unwrap().offset;
    move_part(&mut world, "LeftArm");
    start_with(&mut world, model, 0.4).unwrap();
    assert_eq!(
        powered(&world, "LeftArm"),
        Some(PoweredPart {
            strength: 0.4,
            offset: first
        })
    );
}

#[test]
fn a_powered_start_of_a_blending_part_ends_the_blend_and_records_its_difference() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    command(
        &mut world,
        model,
        json!({ "type": "stop_ragdoll", "blend": 0.3 }),
    )
    .unwrap();
    move_part(&mut world, "LeftArm");
    start_with(&mut world, model, 0.5).unwrap();
    let arm = named(&world, "LeftArm");
    assert_eq!(kind(&world, "LeftArm"), Some(BodyKind::Dynamic));
    assert!(world.get_component::<BlendBack>(arm).is_none());
    assert!(powered(&world, "LeftArm").unwrap().offset.is_some());
}

#[test]
fn a_stop_ends_the_power_of_each_part() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start_with(&mut world, model, 1.0).unwrap();
    command(
        &mut world,
        model,
        json!({ "type": "stop_ragdoll", "blend": 0.3 }),
    )
    .unwrap();
    for bone in PARTS {
        assert_eq!(powered(&world, bone), None, "{bone}");
    }
}
