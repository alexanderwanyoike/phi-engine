//! `StopRagdoll` makes the started parts of a rig kinematic and blends them back to their clip.

mod ragdoll_fixture;

use phi_core::{Entity, Vec3, World};
use phi_scene::{
    apply_scene_command, BlendBack, BlendFrom, BodyImpulse3D, BodyImpulses3D, BodyKind,
    SceneCommand,
};
use ragdoll_fixture::{
    clip_pose, command, full_rig, kind, load, named, rig_of, start, world, ANIMATED, PARTS,
};
use serde_json::json;

fn stop(world: &mut World, model: Entity, blend: f32) -> Result<(), String> {
    command(
        world,
        model,
        json!({ "type": "stop_ragdoll", "blend": blend }),
    )
}

fn blend_back(world: &World, name: &str) -> Option<BlendBack> {
    world
        .get_component::<BlendBack>(named(world, name))
        .copied()
}

fn started() -> (World, Entity) {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    start(&mut world, model).unwrap();
    (world, model)
}

#[test]
fn a_stop_makes_each_started_part_kinematic_and_blends_it_from_its_physics_pose() {
    let (mut world, model) = started();
    let clips: Vec<_> = PARTS.iter().map(|part| clip_pose(&world, part)).collect();
    assert_eq!(stop(&mut world, model, 0.4), Ok(()));
    for (part, clip) in PARTS.iter().zip(clips) {
        assert_eq!(kind(&world, part), Some(BodyKind::Kinematic), "{part}");
        assert_eq!(
            clip_pose(&world, part),
            clip,
            "the clip pose of {part} stays"
        );
        let blend = BlendBack {
            duration: 0.4,
            elapsed: 0.0,
            from: BlendFrom::Physics,
        };
        assert_eq!(blend_back(&world, part), Some(blend), "{part}");
    }
    for bone in ANIMATED {
        assert_eq!(blend_back(&world, bone), None, "{bone}");
    }
}

#[test]
fn a_stop_of_a_rig_that_is_off_changes_nothing() {
    let mut world = world(true);
    let model = load(&mut world, Some(full_rig()));
    assert_eq!(stop(&mut world, model, 0.4), Ok(()));
    for part in PARTS {
        assert_eq!(kind(&world, part), Some(BodyKind::Kinematic), "{part}");
        assert_eq!(blend_back(&world, part), None, "{part}");
    }
}

#[test]
fn a_stop_in_a_blend_only_makes_the_blend_shorter() {
    let (mut world, model) = started();
    stop(&mut world, model, 0.4).unwrap();
    let hips = named(&world, "Hips");
    let mut blend = blend_back(&world, "Hips").unwrap();
    blend.elapsed = 0.1;
    blend.from = BlendFrom::Kept(Default::default());
    world.insert_component(hips, blend);

    stop(&mut world, model, 0.3).unwrap();
    assert_eq!(blend_back(&world, "Hips"), Some(blend), "0.3 s are left");
    stop(&mut world, model, 0.2).unwrap();
    let shorter = BlendBack {
        duration: 0.2,
        elapsed: 0.0,
        from: BlendFrom::Now,
    };
    assert_eq!(blend_back(&world, "Hips"), Some(shorter));
    stop(&mut world, model, 0.0).unwrap();
    let now = BlendBack {
        duration: 0.0,
        ..shorter
    };
    assert_eq!(blend_back(&world, "Hips"), Some(now));
}

#[test]
fn a_start_in_a_blend_makes_the_parts_limp_again() {
    let (mut world, model) = started();
    let clips: Vec<_> = PARTS.iter().map(|part| clip_pose(&world, part)).collect();
    stop(&mut world, model, 0.4).unwrap();
    start(&mut world, model).unwrap();
    for (part, clip) in PARTS.iter().zip(clips) {
        assert_eq!(kind(&world, part), Some(BodyKind::Dynamic), "{part}");
        assert_eq!(blend_back(&world, part), None, "{part}");
        assert_eq!(clip_pose(&world, part), clip, "{part}");
    }
}

#[test]
fn a_stop_drops_the_impulses_on_its_parts_from_the_same_phase() {
    let (mut world, model) = started();
    let (hips, other) = (named(&world, "Hips"), named(&world, "Spine"));
    let impulse = |entity| BodyImpulse3D {
        entity,
        impulse: Vec3::X,
        at: None,
    };
    world.insert_resource(BodyImpulses3D(vec![impulse(hips), impulse(other)]));
    stop(&mut world, model, 0.4).unwrap();
    let impulses = world.get_resource::<BodyImpulses3D>().unwrap();
    let left: Vec<_> = impulses.0.iter().map(|impulse| impulse.entity).collect();
    assert_eq!(left, vec![other]);
}

#[test]
fn a_stop_needs_a_finite_blend_time_of_zero_or_more_seconds() {
    let (mut world, model) = started();
    let message = |blend: &str| {
        format!("StopRagdoll needs a finite blend time of 0 or more seconds. It got {blend}.")
    };
    assert_eq!(stop(&mut world, model, -1.0), Err(message("-1")));
    // JSON has no NaN and no infinity, so only Rust can send them.
    for (blend, text) in [(f32::NAN, "NaN"), (f32::INFINITY, "inf")] {
        let command = SceneCommand::StopRagdoll {
            id: model.to_u64(),
            blend,
        };
        let error = apply_scene_command(&mut world, command).unwrap_err();
        assert_eq!(error.to_string(), message(text));
    }
    assert_eq!(blend_back(&world, "Hips"), None);
}

#[test]
fn a_shorter_stop_before_the_first_blend_step_still_blends_from_physics() {
    let (mut world, model) = started();
    stop(&mut world, model, 0.5).unwrap();
    stop(&mut world, model, 0.3).unwrap();
    let blend = BlendBack {
        duration: 0.3,
        elapsed: 0.0,
        from: BlendFrom::Physics,
    };
    assert_eq!(blend_back(&world, "Hips"), Some(blend));
}

#[test]
fn a_stop_needs_a_model_with_a_rig_and_the_plugin() {
    let mut world = world(true);
    let model = load(&mut world, None);
    let id = model.to_u64();
    assert_eq!(
        stop(&mut world, model, 0.4),
        Err(format!(
            "entity {id} is no model with a physics rig, so it has no ragdoll. Give its \
             model placement a physics_rig."
        ))
    );
    let mut world = ragdoll_fixture::world(false);
    let model = load(&mut world, Some(rig_of(Vec::new())));
    assert_eq!(
        stop(&mut world, model, 0.4),
        Err(
            "PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml."
                .to_owned()
        )
    );
}

#[test]
fn an_impulse_on_a_part_that_blends_gives_the_error_of_a_kinematic_body() {
    let impulse = |world: &mut World| {
        let hips = named(world, "Hips").to_u64();
        let command: SceneCommand = serde_json::from_value(
            json!({ "type": "apply_impulse", "id": hips, "impulse": [0, 1, 0] }),
        )
        .unwrap();
        apply_scene_command(world, command)
            .map(|_| ())
            .map_err(|error| error.to_string())
    };
    let mut kinematic = world(true);
    load(&mut kinematic, Some(full_rig()));
    let expected = impulse(&mut kinematic).unwrap_err();
    let (mut world, model) = started();
    assert!(impulse(&mut world).is_ok());
    stop(&mut world, model, 0.4).unwrap();
    assert_eq!(impulse(&mut world), Err(expected));
}
