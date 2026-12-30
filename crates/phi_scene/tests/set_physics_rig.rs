//! `SetPhysicsRig` gives a live model a new rig: it stops the ragdoll at once and makes new parts.

mod ragdoll_fixture;

use phi_scene::{
    export_scene, ragdoll_state, BlendBack, BodyImpulse3D, BodyImpulses3D, Collider3D,
    ColliderShape3D, Joint, NewRig, PhysicsRig, PoweredPart, RagdollState, RigPart,
};
use ragdoll_fixture::{
    clip_pose, command, full_rig, kind, load, named, part, rig_of, start, world, PARTS,
};
use serde_json::{json, Value};

fn set_rig(world: &mut phi_core::World, model: phi_core::Entity, rig: Value) -> Result<(), String> {
    command(
        world,
        model,
        json!({ "type": "set_physics_rig", "rig": rig }),
    )
}

/// Hips and LeftArm, with a larger LeftArm on a ball. Chest has no part now.
fn new_rig() -> Value {
    let mut arm = part("LeftArm", Some(json!({ "kind": "ball" })));
    arm["shape"] = json!({ "sphere": { "radius": 0.25 } });
    rig_of(vec![part("Hips", None), arm])
}

fn radius(world: &phi_core::World, bone: &str) -> Option<f32> {
    let collider = world.get_component::<Collider3D>(named(world, bone))?;
    match collider.shape {
        ColliderShape3D::Sphere { radius } => Some(radius),
        _ => None,
    }
}

#[test]
fn a_new_rig_removes_the_old_parts_and_makes_the_new_ones() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    world.remove_component::<NewRig>(model);
    assert_eq!(set_rig(&mut world, model, new_rig()), Ok(()));
    let chest = named(&world, "Chest");
    assert_eq!(kind(&world, "Chest"), None);
    assert!(world.get_component::<Collider3D>(chest).is_none());
    assert!(world.get_component::<Joint>(chest).is_none());
    assert!(world.get_component::<RigPart>(chest).is_none());
    assert_eq!(radius(&world, "LeftArm"), Some(0.25));
    assert!(world
        .get_component::<Joint>(named(&world, "LeftArm"))
        .is_some());
    assert!(kind(&world, "Hips").is_some());
    assert!(
        world.get_component::<NewRig>(model).is_some(),
        "the new parts need their pairs"
    );
    let rig = world.get_component::<PhysicsRig>(model).unwrap();
    assert_eq!(
        serde_json::to_value(&rig.file).unwrap()["parts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(
        exported["entities"][0]["physics_rig"]["parts"][1]["shape"],
        json!({ "sphere": { "radius": 0.25 } })
    );
}

#[test]
fn a_new_rig_stops_the_ragdoll_at_once() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    command(
        &mut world,
        model,
        json!({ "type": "start_ragdoll", "strength": 0.5 }),
    )
    .unwrap();
    assert_eq!(ragdoll_state(&world, model), RagdollState::Powered);
    assert_eq!(set_rig(&mut world, model, new_rig()), Ok(()));
    assert_eq!(ragdoll_state(&world, model), RagdollState::Off);
    for bone in PARTS {
        let entity = named(&world, bone);
        assert_eq!(clip_pose(&world, bone), None, "{bone}");
        assert!(
            world.get_component::<PoweredPart>(entity).is_none(),
            "{bone}"
        );
        assert!(world.get_component::<BlendBack>(entity).is_none(), "{bone}");
    }
    assert_eq!(kind(&world, "Hips"), Some(phi_scene::BodyKind::Kinematic));
    assert_eq!(start(&mut world, model), Ok(()));
}

#[test]
fn the_same_rig_changes_nothing() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    world.remove_component::<NewRig>(model);
    assert_eq!(set_rig(&mut world, model, full_rig()), Ok(()));
    assert_eq!(ragdoll_state(&world, model), RagdollState::Limp);
    assert!(world.get_component::<NewRig>(model).is_none());
}

#[test]
fn a_wrong_rig_gives_the_error_of_the_load_and_keeps_the_old_rig() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    let wrong = rig_of(vec![part("Hips", None), part("LeftArn", None)]);
    assert_eq!(
        set_rig(&mut world, model, wrong),
        Err(
            "model.physics_rig.parts[1].bone: assets/models/rig.glb has no bone LeftArn. Did you \
             mean LeftArm?"
                .to_owned()
        )
    );
    assert_eq!(ragdoll_state(&world, model), RagdollState::Limp);
    assert!(world
        .get_component::<Joint>(named(&world, "Chest"))
        .is_some());
}

#[test]
fn a_new_rig_needs_a_model_with_a_rig_and_the_plugin() {
    let mut world = world(true);
    let model = load(&mut world, None);
    let id = model.to_u64();
    assert_eq!(
        set_rig(&mut world, model, new_rig()),
        Err(format!(
            "entity {id} is no model with a physics rig, so it has no ragdoll. Give its model \
             placement a physics_rig."
        ))
    );
    let mut off = ragdoll_fixture::world(false);
    let model = load(&mut off, Some(rig_of(Vec::new())));
    assert_eq!(
        set_rig(&mut off, model, new_rig()),
        Err(
            "model.physics_rig: ragdolls are off. Set ragdoll = true in [plugins] of phi.toml."
                .to_owned()
        ),
        "the error of a load names the plugin that the parts need"
    );
}

#[test]
fn a_new_rig_gives_the_old_parts_their_clip_pose_back() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    let chest = named(&world, "Chest");
    let pose = clip_pose(&world, "Chest").unwrap().0;
    let mut fallen = pose;
    fallen.position.y -= 1.0;
    world.insert_component(chest, fallen);
    assert_eq!(set_rig(&mut world, model, new_rig()), Ok(()));
    assert_eq!(ragdoll_fixture::transform(&world, "Chest"), pose);
}

#[test]
fn a_new_rig_drops_the_impulses_of_the_old_parts() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    let impulse = |entity| BodyImpulse3D {
        entity,
        impulse: phi_core::Vec3::new(0.0, 0.0, 1.0),
        at: None,
    };
    let (chest, hips) = (named(&world, "Chest"), named(&world, "Hips"));
    world.insert_resource(BodyImpulses3D(vec![impulse(chest), impulse(hips)]));
    assert_eq!(set_rig(&mut world, model, new_rig()), Ok(()));
    let impulses = &world.get_resource::<BodyImpulses3D>().unwrap().0;
    assert!(impulses.is_empty(), "{impulses:?}");
}

/// The rest pose of the joint of each part with a joint.
fn rests(world: &phi_core::World) -> Vec<(&'static str, phi_scene::JointPose)> {
    PARTS
        .into_iter()
        .filter_map(|bone| {
            let rest = world.get_component::<phi_scene::JointRest>(named(world, bone))?;
            Some((bone, rest.pose))
        })
        .collect()
}

fn load_animated(world: &mut phi_core::World, rig: Value) -> phi_core::Entity {
    let scene: phi_scene::SceneDocument = serde_json::from_value(json!({
        "version": 24,
        "entities": [{ "name": "Body", "model": ragdoll_fixture::MODEL, "animator": {}, "physics_rig": rig }]
    }))
    .unwrap();
    phi_scene::load_scene_into_world(world, &scene).unwrap();
    named(world, "Body")
}

#[test]
fn a_new_rig_rests_in_the_rest_pose_of_the_model_and_not_in_the_pose_of_this_moment() {
    let mut loaded = world(true);
    load_animated(&mut loaded, new_rig());
    let mut world = world(true);
    let model = load_animated(&mut world, full_rig());
    for (bone, degrees) in [
        ("Hips", 10.0),
        ("Spine", 30.0),
        ("Chest", -20.0),
        ("LeftArm", 45.0),
    ] {
        let entity = named(&world, bone);
        world
            .get_component_mut::<phi_core::Transform3D>(entity)
            .unwrap()
            .rotation = phi_core::Quat::from_rotation_x(f32::to_radians(degrees));
    }
    assert_eq!(set_rig(&mut world, model, new_rig()), Ok(()));
    let (now, rest) = (rests(&world), rests(&loaded));
    assert_eq!(now.len(), rest.len());
    for ((bone, now), (_, rest)) in now.into_iter().zip(rest) {
        let (
            phi_scene::JointPose::In3D { position, rotation },
            phi_scene::JointPose::In3D {
                position: rest_position,
                rotation: rest_rotation,
            },
        ) = (now, rest)
        else {
            panic!("{bone} has a 3D joint");
        };
        assert!(
            position.abs_diff_eq(rest_position, 1e-5),
            "{bone}: {position} {rest_position}"
        );
        assert!(
            rotation.abs_diff_eq(rest_rotation, 1e-5),
            "{bone}: {rotation} {rest_rotation}"
        );
    }
}
