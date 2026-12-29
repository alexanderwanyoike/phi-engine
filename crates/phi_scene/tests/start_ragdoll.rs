//! `StartRagdoll` makes each part of a rig dynamic and keeps the clip pose of its bone apart.

mod ragdoll_fixture;

use phi_core::{Transform3D, Vec3};
use phi_scene::{export_scene, load_scene_into_world, BodyKind, ClipPose, RigPart};
use ragdoll_fixture::{
    clip_pose, full_rig, kind, load, named, part, rig_of, start, transform, world, ANIMATED, PARTS,
};
use serde_json::json;

#[test]
fn a_start_makes_each_part_dynamic_and_keeps_its_pose_as_the_clip_pose() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    let before: Vec<_> = PARTS
        .iter()
        .chain(&ANIMATED)
        .map(|bone| transform(&world, bone))
        .collect();
    assert_eq!(start(&mut world, model), Ok(()));
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Dynamic), "{bone}");
        assert_eq!(
            clip_pose(&world, bone),
            Some(ClipPose(transform(&world, bone))),
            "{bone}"
        );
    }
    for bone in ANIMATED {
        assert_eq!(kind(&world, bone), None, "{bone}");
        assert_eq!(clip_pose(&world, bone), None, "{bone}");
    }
    let after: Vec<_> = PARTS
        .iter()
        .chain(&ANIMATED)
        .map(|bone| transform(&world, bone))
        .collect();
    assert_eq!(after, before, "the start moves no bone");
}

#[test]
fn a_second_start_on_a_limp_ragdoll_changes_nothing() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    let hips = named(&world, "Hips");
    let first = clip_pose(&world, "Hips");
    // The physics step moves a limp part.
    world.insert_component(hips, Transform3D::from_xyz(0.0, 0.2, 0.0));
    assert!(start(&mut world, model).is_ok());
    assert_eq!(clip_pose(&world, "Hips"), first);
    assert_eq!(
        transform(&world, "Hips"),
        Transform3D::from_xyz(0.0, 0.2, 0.0)
    );
    assert_eq!(kind(&world, "Hips"), Some(BodyKind::Dynamic));
}

#[test]
fn a_start_needs_a_model_with_a_rig() {
    let mut world = world(true);
    let model = load(&mut world, None);
    let id = model.to_u64();
    assert_eq!(
        start(&mut world, model),
        Err(format!(
            "entity {id} is no model with a physics rig, so it cannot start a ragdoll. Give \
             its model placement a physics_rig."
        ))
    );
    let bone = named(&world, "Hips");
    let bone_id = bone.to_u64();
    assert_eq!(
        start(&mut world, bone),
        Err(format!(
            "entity {bone_id} is no model with a physics rig, so it cannot start a ragdoll. \
             Give its model placement a physics_rig."
        ))
    );
    world.despawn(model);
    assert!(start(&mut world, model).is_err_and(|error| error.contains(&id.to_string())));
}

#[test]
fn a_start_needs_a_joint_on_each_part_below_another_part() {
    let mut world = world(true);
    let rig = rig_of(vec![
        part("Hips", None),
        part("Chest", Some(json!({ "kind": "ball" }))),
        part("LeftArm", None),
    ]);
    let model = load(&mut world, Some(rig));
    assert_eq!(
        start(&mut world, model),
        Err("The part LeftArm has no joint, so this rig cannot start a ragdoll. Add a joint to its \
             part in physics_rig."
            .to_owned())
    );
    for bone in PARTS {
        assert_eq!(kind(&world, bone), Some(BodyKind::Kinematic), "{bone}");
        assert_eq!(clip_pose(&world, bone), None, "{bone}");
    }
}

#[test]
fn a_start_needs_the_ragdoll_plugin() {
    let mut world = world(false);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert_eq!(
        start(&mut world, model),
        Err(
            "PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml."
                .to_owned()
        )
    );
}

#[test]
fn a_rig_with_no_parts_starts_with_no_change() {
    let mut world = world(true);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert!(start(&mut world, model).is_ok());
    assert!(world.query::<ClipPose>().is_empty());
}

#[test]
fn the_export_of_a_limp_ragdoll_loads_again_as_an_animated_rig() {
    let mut started = world(true);
    let model = load(&mut started, Some(full_rig()));
    start(&mut started, model).unwrap();
    for bone in PARTS {
        let entity = named(&started, bone);
        started.insert_component(entity, Transform3D::from_xyz(1.0, -0.5, 2.0));
    }
    let exported = export_scene(&started).unwrap();
    let text = serde_json::to_value(&exported).unwrap();
    let entities = text["entities"].as_array().unwrap();
    assert_eq!(entities.len(), 1, "{text}");
    for field in ["body", "collider3d", "joint", "children"] {
        assert!(entities[0].get(field).is_none(), "{field} in {text}");
    }

    let mut loaded = world(true);
    load_scene_into_world(&mut loaded, &exported).unwrap();
    assert!(loaded.query::<ClipPose>().is_empty());
    let model = named(&loaded, "Body");
    for bone in PARTS {
        assert_eq!(kind(&loaded, bone), Some(BodyKind::Kinematic), "{bone}");
        let part = loaded.get_component::<RigPart>(named(&loaded, bone));
        assert_eq!(part.map(|part| part.model), Some(model), "{bone}");
        assert_ne!(
            transform(&loaded, bone).position,
            Vec3::new(1.0, -0.5, 2.0),
            "{bone} has the pose of its file"
        );
    }
}
