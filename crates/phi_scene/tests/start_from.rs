//! `StartRagdoll` with `from` makes only the parts from that bone down dynamic.

mod ragdoll_fixture;

use phi_core::{Entity, Transform3D, World};
use phi_scene::{BodyKind, ClipPose};
use ragdoll_fixture::{
    clip_pose, command, full_rig, kind, load, named, part, rig_of, start, transform, world, PARTS,
};
use serde_json::json;

fn start_from(world: &mut World, model: Entity, bone: &str) -> Result<(), String> {
    command(
        world,
        model,
        json!({ "type": "start_ragdoll", "from": bone }),
    )
}

fn assert_animated(world: &World, bone: &str) {
    assert_eq!(kind(world, bone), Some(BodyKind::Kinematic), "{bone}");
    assert_eq!(clip_pose(world, bone), None, "{bone}");
}

fn assert_started(world: &World, bone: &str) {
    assert_eq!(kind(world, bone), Some(BodyKind::Dynamic), "{bone}");
    assert!(clip_pose(world, bone).is_some(), "{bone}");
}

#[test]
fn a_start_from_a_bone_makes_only_the_parts_from_it_down_dynamic() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    assert_eq!(start_from(&mut world, model, "Chest"), Ok(()));
    assert_animated(&world, "Hips");
    for bone in ["Chest", "LeftArm"] {
        assert_started(&world, bone);
        assert_eq!(
            clip_pose(&world, bone),
            Some(ClipPose(transform(&world, bone))),
            "{bone}"
        );
    }
}

#[test]
fn a_start_from_the_top_part_starts_all_parts() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start_from(&mut world, model, "Hips").unwrap();
    for bone in PARTS {
        assert_started(&world, bone);
    }
}

#[test]
fn a_second_start_from_a_bone_further_up_adds_its_parts_and_keeps_the_limp_ones() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start_from(&mut world, model, "LeftArm").unwrap();
    assert_animated(&world, "Chest");
    let arm = named(&world, "LeftArm");
    let first = clip_pose(&world, "LeftArm");
    // The physics step moves a limp part.
    world.insert_component(arm, Transform3D::from_xyz(0.0, -0.2, 0.0));
    start_from(&mut world, model, "Chest").unwrap();
    assert_animated(&world, "Hips");
    assert_started(&world, "Chest");
    assert_eq!(clip_pose(&world, "LeftArm"), first);
    assert_eq!(
        transform(&world, "LeftArm"),
        Transform3D::from_xyz(0.0, -0.2, 0.0)
    );
    start(&mut world, model).unwrap();
    for bone in PARTS {
        assert_started(&world, bone);
    }
}

#[test]
fn a_start_from_a_bone_with_no_part_names_the_parts_of_the_rig() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    for bone in ["Spine", "Tail"] {
        assert_eq!(
            start_from(&mut world, model, bone),
            Err(format!(
                "The rig of assets/models/rig.glb has no part on {bone}. It has Hips, Chest, \
                 LeftArm."
            ))
        );
    }
    for bone in PARTS {
        assert_animated(&world, bone);
    }
}

#[test]
fn a_start_from_a_bone_needs_a_joint_only_on_the_parts_that_it_starts() {
    let mut world = world(true);
    let rig = rig_of(vec![
        part("Hips", None),
        part("Chest", None),
        part(
            "LeftArm",
            Some(json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-90, 10] })),
        ),
    ]);
    let model = load(&mut world, Some(rig));
    // Chest has the kinematic Hips above it, so it needs a joint to them.
    assert_eq!(
        start_from(&mut world, model, "Chest"),
        Err(
            "The part Chest has no joint, so this rig cannot start a ragdoll. Add a joint to its \
             part in physics_rig."
                .to_owned()
        )
    );
    assert_animated(&world, "LeftArm");
    assert_eq!(start_from(&mut world, model, "LeftArm"), Ok(()));
    assert_started(&world, "LeftArm");
    assert_animated(&world, "Chest");
}

#[test]
fn a_second_start_from_a_bone_whose_parts_all_started_changes_nothing() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start_from(&mut world, model, "Chest").unwrap();
    let arm = named(&world, "LeftArm");
    let first = clip_pose(&world, "LeftArm");
    world.insert_component(arm, Transform3D::from_xyz(0.0, -0.2, 0.0));
    assert_eq!(start_from(&mut world, model, "LeftArm"), Ok(()));
    assert_started(&world, "LeftArm");
    assert_eq!(clip_pose(&world, "LeftArm"), first);
    assert_eq!(
        transform(&world, "LeftArm"),
        Transform3D::from_xyz(0.0, -0.2, 0.0)
    );
    assert_animated(&world, "Hips");
}

#[test]
fn the_error_of_a_start_from_a_bone_names_the_parts_in_the_order_of_the_rig() {
    let mut world = world(true);
    let rig = rig_of(vec![
        part("Hips", None),
        part("LeftUpLeg", Some(json!({ "kind": "ball" }))),
        part("Chest", Some(json!({ "kind": "ball" }))),
    ]);
    let model = load(&mut world, Some(rig));
    assert_eq!(
        start_from(&mut world, model, "Spine"),
        Err(
            "The rig of assets/models/rig.glb has no part on Spine. It has Hips, LeftUpLeg, Chest."
                .to_owned()
        )
    );
    let mut world = ragdoll_fixture::world(true);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert_eq!(
        start_from(&mut world, model, "Spine"),
        Err("The rig of assets/models/rig.glb has no part on Spine. It has no parts.".to_owned())
    );
}
