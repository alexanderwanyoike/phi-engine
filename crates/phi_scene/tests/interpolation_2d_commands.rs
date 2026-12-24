//! Tests the scene commands that change the interpolation of a 2D body.

use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{
    apply_scene_command, Body, BodyKind, InterpolatedPose2D, InterpolatedPose3D, PhysicsTeleport2D,
    PhysicsTeleport3D, SceneCommand,
};

/// A body that moved from the origin to (4, 0) in the last fixed step.
fn moving_body(world: &mut World, kind: BodyKind) -> Entity {
    let entity = world.spawn();
    let current = Transform2D::from_xy(4.0, 0.0);
    world.insert_component(entity, current);
    world.insert_component(
        entity,
        Body {
            kind,
            ..Body::default()
        },
    );
    let mut pose = InterpolatedPose2D::new(Transform2D::default());
    pose.advance(current, true);
    world.insert_component(entity, pose);
    entity
}

fn pose(world: &World, entity: Entity) -> InterpolatedPose2D {
    *world.get_component(entity).unwrap()
}

fn reset(entity: Entity) -> SceneCommand {
    SceneCommand::ResetPhysicsInterpolation {
        id: entity.to_u64(),
    }
}

#[test]
fn a_reset_sets_both_poses_of_a_2d_body_and_marks_a_teleport() {
    let mut world = World::new();
    let entity = moving_body(&mut world, BodyKind::Dynamic);
    apply_scene_command(&mut world, reset(entity)).unwrap();
    let now = Transform2D::from_xy(4.0, 0.0);
    assert_eq!(pose(&world, entity), InterpolatedPose2D::new(now));
    assert!(world.get_component::<PhysicsTeleport2D>(entity).is_some());
    assert!(world.get_component::<InterpolatedPose3D>(entity).is_none());
    assert!(world.get_component::<PhysicsTeleport3D>(entity).is_none());
}

#[test]
fn a_refused_reset_says_which_body_it_needs() {
    let mut world = World::new();
    let still = moving_body(&mut world, BodyKind::Static);
    let deep = world.spawn();
    world.insert_component(deep, Transform3D::default());
    world.insert_component(deep, Body::default());
    let empty = world.spawn();
    for (entity, body) in [
        (still, "a moving root 2D body"),
        (deep, "a moving root 3D body"),
        (empty, "a moving root body"),
    ] {
        let error = apply_scene_command(&mut world, reset(entity)).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "entity {} needs {body} to reset physics interpolation",
                entity.to_u64()
            )
        );
    }
}
