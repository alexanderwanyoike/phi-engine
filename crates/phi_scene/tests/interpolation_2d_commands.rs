//! Tests the scene commands that change the interpolation of a 2D body.

use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{
    apply_scene_command, Body, BodyKind, Collider2D, InterpolatedPose2D, InterpolatedPose3D,
    PhysicsFields, PhysicsTeleport2D, PhysicsTeleport3D, SceneCommand,
};
use serde_json::json;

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
        (
            still,
            "a moving root 2D body, a 2D character below a parent or a dynamic 2D body on an enabled joint",
        ),
        (
            deep,
            "a moving root 3D body, a 3D character below a parent or a dynamic 3D body on an enabled joint",
        ),
        (
            empty,
            "a moving root body, a character below a parent or a dynamic body on an enabled joint",
        ),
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

fn update(world: &mut World, entity: Entity, mut args: serde_json::Value) {
    args["id"] = json!(entity.to_u64());
    let args = serde_json::from_value(args).unwrap();
    apply_scene_command(world, SceneCommand::UpdateEntity(args)).unwrap();
}

#[test]
fn an_update_of_the_place_or_the_angle_leaves_no_old_2d_pose() {
    for args in [
        json!({"x": 9.0}),
        json!({"y": 9.0}),
        json!({"rotation": 1.0}),
    ] {
        let mut world = World::new();
        let entity = moving_body(&mut world, BodyKind::Dynamic);
        update(&mut world, entity, args.clone());
        let now = *world.get_component::<Transform2D>(entity).unwrap();
        assert_eq!(pose(&world, entity), InterpolatedPose2D::new(now), "{args}");
        assert!(world.get_component::<PhysicsTeleport2D>(entity).is_some());
    }
}

#[test]
fn an_update_that_does_not_move_the_2d_body_keeps_its_poses() {
    let mut world = World::new();
    let entity = moving_body(&mut world, BodyKind::Dynamic);
    let before = pose(&world, entity);
    update(
        &mut world,
        entity,
        json!({"x": 4.0, "z": 3.0, "scale_x": 2.0}),
    );
    assert_eq!(pose(&world, entity), before);
    assert!(world.get_component::<PhysicsTeleport2D>(entity).is_none());
}

#[test]
fn an_update_resets_only_the_poses_of_the_dimension_of_the_body() {
    let mut world = World::new();
    let flat = moving_body(&mut world, BodyKind::Dynamic);
    world.insert_component(flat, Collider2D::default());
    world.insert_component(flat, Transform3D::default());
    let before = pose(&world, flat);
    // A rotation with four numbers changes only the 3D transform.
    update(
        &mut world,
        flat,
        json!({"rotation3d": [0.0, 1.0, 0.0, 0.0]}),
    );
    assert_eq!(pose(&world, flat), before);

    let deep = moving_body(&mut world, BodyKind::Dynamic);
    world.insert_component(deep, Transform3D::default());
    world.insert_component(deep, InterpolatedPose3D::new(Transform3D::default()));
    let before = pose(&world, deep);
    update(&mut world, deep, json!({"x": 9.0}));
    assert_eq!(pose(&world, deep), before);
    assert!(world.get_component::<PhysicsTeleport2D>(deep).is_none());
    assert!(world.get_component::<PhysicsTeleport3D>(deep).is_some());
}

fn set_body(world: &mut World, entity: Entity, kind: BodyKind) {
    let fields = PhysicsFields {
        body: Some(Body {
            kind,
            ..Body::default()
        }),
        ..PhysicsFields::default()
    };
    let command = SceneCommand::SetPhysics {
        id: entity.to_u64(),
        fields: Box::new(fields),
    };
    apply_scene_command(world, command).unwrap();
}

#[test]
fn a_2d_body_that_does_not_move_now_loses_its_old_poses() {
    let mut world = World::new();
    let entity = moving_body(&mut world, BodyKind::Dynamic);
    let before = pose(&world, entity);
    set_body(&mut world, entity, BodyKind::Kinematic);
    assert_eq!(pose(&world, entity), before);
    set_body(&mut world, entity, BodyKind::Static);
    assert!(world.get_component::<InterpolatedPose2D>(entity).is_none());
}
