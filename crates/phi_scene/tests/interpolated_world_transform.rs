use glam::Affine3A;
use phi_core::{Entity, Transform2D, Transform3D, Vec2, World};
use phi_scene::{
    has_interpolated_body_2d, has_interpolated_body_3d, propagate_transforms,
    render_world_transform_2d, render_world_transform_3d, set_parent, world_transform_3d, Body,
    BodyKind, CharacterBody, GlobalTransform3D, InterpolatedPose2D, InterpolatedPose3D,
    KeepTransform, PhysicsInterpolationEnabled,
};

fn spawn_with(world: &mut World, local: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, local);
    entity
}

fn attach(world: &mut World, child: Entity, parent: Entity) {
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
}

fn global_3d(world: &World, entity: Entity) -> Affine3A {
    world.get_component::<GlobalTransform3D>(entity).unwrap().0
}

#[test]
fn a_nested_interpolated_body_moves_its_mesh_child_with_its_local_history() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let current = Transform3D::from_xyz(8.0, 0.0, 0.0);
    let body = spawn_with(&mut world, current);
    let mesh = spawn_with(&mut world, Transform3D::from_xyz(2.0, 0.0, 0.0));
    attach(&mut world, body, parent);
    attach(&mut world, mesh, body);
    world.insert_component(
        body,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    let mut pose = InterpolatedPose3D::new(Transform3D::from_xyz(3.0, 0.0, 0.0));
    pose.advance(current, true);
    world.insert_component(body, pose);

    propagate_transforms(&mut world);

    assert_eq!(global_3d(&world, mesh).translation.x, 15.0);
    assert_eq!(
        render_world_transform_3d(&world, mesh)
            .unwrap()
            .0
            .translation
            .x,
        15.0
    );
    assert_eq!(
        world_transform_3d(&world, mesh).unwrap().0.translation.x,
        20.0
    );

    world.insert_resource(PhysicsInterpolationEnabled(false));
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 20.0);
    assert_eq!(
        render_world_transform_3d(&world, mesh)
            .unwrap()
            .0
            .translation
            .x,
        20.0
    );

    world.insert_resource(PhysicsInterpolationEnabled(true));
    world.get_component_mut::<Body>(body).unwrap().kind = BodyKind::Static;
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 20.0);
    world.get_component_mut::<Body>(body).unwrap().kind = BodyKind::Dynamic;

    let new_parent = spawn_with(&mut world, Transform3D::from_xyz(50.0, 0.0, 0.0));
    attach(&mut world, body, new_parent);
    propagate_transforms(&mut world);
    assert_eq!(global_3d(&world, mesh).translation.x, 60.0);
}

#[test]
fn only_a_moving_2d_body_uses_its_2d_history() {
    let mut world = World::new();
    let current = Transform2D::from_xy(8.0, 0.0);
    let entity = world.spawn();
    world.insert_component(entity, current);
    let mut pose = InterpolatedPose2D::new(Transform2D::from_xy(3.0, 0.0));
    pose.advance(current, true);
    world.insert_component(entity, pose);
    let rendered_x = |world: &World| {
        render_world_transform_2d(world, entity)
            .unwrap()
            .affine
            .translation
            .x
    };

    assert_eq!(rendered_x(&world), 8.0, "no body");
    for (kind, x) in [
        (BodyKind::Static, 8.0),
        (BodyKind::Kinematic, 3.0),
        (BodyKind::Dynamic, 3.0),
    ] {
        world.insert_component(
            entity,
            Body {
                kind,
                ..Body::default()
            },
        );
        assert_eq!(rendered_x(&world), x, "{kind:?}");
        assert_eq!(
            has_interpolated_body_2d(&world, entity),
            kind != BodyKind::Static
        );
        assert!(!has_interpolated_body_3d(&world, entity));
    }

    world.insert_component(entity, Transform3D::default());
    assert_eq!(rendered_x(&world), 8.0, "a 3D body with both transforms");
    assert!(!has_interpolated_body_2d(&world, entity));
    world.remove_component::<Transform3D>(entity);

    world.remove_component::<Body>(entity);
    world.insert_component(entity, CharacterBody::default());
    assert_eq!(rendered_x(&world), 3.0, "a 2D character");
    assert!(has_interpolated_body_2d(&world, entity));

    let parent = world.spawn();
    attach(&mut world, entity, parent);
    assert!(
        !has_interpolated_body_2d(&world, entity),
        "physics writes no history for a character below a parent"
    );
}

/// A body keeps an angle such as 3 pi / 2 until it turns. Then physics gives the angle from -pi to
/// pi, so the two numbers are far apart and the turn is small.
#[test]
fn a_2d_body_that_starts_to_turn_is_shown_on_the_short_way() {
    let start = 3.0 * std::f32::consts::FRAC_PI_2;
    for turn in [0.02_f32, -0.02] {
        let before = Transform2D::default().with_rotation(start);
        let after = before.with_rotation(Vec2::from_angle(start + turn).to_angle());
        assert!((after.rotation - before.rotation).abs() > 6.0);
        let mut pose = InterpolatedPose2D::new(before);
        pose.advance(after, true);
        for fraction in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let shown = pose.transform(fraction, after).rotation;
            let moved = Vec2::from_angle(shown - start).to_angle();
            assert!(
                (moved - turn * fraction).abs() < 1e-5,
                "{turn} at {fraction}: {moved}"
            );
        }
    }
}

#[test]
fn a_bone_with_a_clip_pose_and_no_body_draws_between_its_last_two_poses() {
    let mut world = World::new();
    let parent = spawn_with(&mut world, Transform3D::from_xyz(10.0, 0.0, 0.0));
    let current = Transform3D::from_xyz(4.0, 0.0, 0.0);
    let bone = spawn_with(&mut world, current);
    attach(&mut world, bone, parent);
    world.insert_component(bone, phi_scene::ClipPose(Transform3D::default()));
    let mut pose = InterpolatedPose3D::new(Transform3D::from_xyz(2.0, 0.0, 0.0));
    pose.advance(current, true);
    world.insert_component(bone, pose);
    let mut time = phi_core::Time::default();
    time.accumulator = time.fixed_dt * 0.5;
    world.insert_resource(time);

    let drawn = render_world_transform_3d(&world, bone)
        .unwrap()
        .0
        .translation
        .x;
    assert!((drawn - 13.0).abs() < 1.0e-5, "{drawn}");
    assert!(!has_interpolated_body_3d(&world, bone));
}
