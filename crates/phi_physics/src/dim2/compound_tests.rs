use phi_core::{Entity, Transform2D, Transform3D, Vec2, World};
use phi_scene::{set_parent, world_transform_2d, BodyKind, Collider2D, KeepTransform};

use super::scene::{
    add_body, collider_of, edit, ray_to_the_right, spawn, spawn_part, weightless_world,
    world_position,
};
use crate::PhysicsWorld2D;

/// The lengths of the axes of the entity, which are the scale of its collider.
fn axis_lengths(world: &World, entity: Entity) -> Vec2 {
    let matrix = world_transform_2d(world, entity).unwrap().affine.matrix2;
    Vec2::new(matrix.x_axis.length(), matrix.y_axis.length())
}

fn collider_position(physics: &PhysicsWorld2D, entity: Entity) -> Vec2 {
    let collider = &physics.rapier.colliders[collider_of(physics, entity)];
    Vec2::from_array(collider.translation().to_array())
}

#[test]
fn two_child_colliders_fall_as_one_dynamic_body() {
    let mut world = World::new();
    let parent = spawn(&mut world, Transform2D::from_xy(0.0, 3.0), None);
    add_body(&mut world, parent, BodyKind::Dynamic);
    let parts =
        [-1.0, 1.0].map(|x| spawn_part(&mut world, Transform2D::from_xy(x, 0.0), Some(parent)));
    let floor = Transform2D::from_xy(0.0, -0.5).with_scale(20.0, 1.0);
    spawn_part(&mut world, floor, None);

    let mut physics = PhysicsWorld2D::default();
    for _ in 0..180 {
        physics.step(&mut world);
    }

    let handle = physics.bodies[&parent.index].handle;
    assert_eq!(physics.rapier.bodies[handle].colliders().len(), 2);
    assert!((world_position(&world, parent).y - 0.5).abs() < 0.03);
    for (part, x) in parts.into_iter().zip([-1.0, 1.0]) {
        let collider = &physics.rapier.colliders[collider_of(&physics, part)];
        assert_eq!(collider.parent(), Some(handle));
        assert!(!physics.bodies.contains_key(&part.index));
        assert!((world_position(&world, part).y - 0.5).abs() < 0.03);
        assert_eq!(edit(&mut world, part).position, Vec2::new(x, 0.0));
    }
}

#[test]
fn removing_one_child_keeps_the_parent_and_other_collider() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, parent, BodyKind::Dynamic);
    let [left, right] =
        [-2.0, 2.0].map(|x| spawn_part(&mut world, Transform2D::from_xy(x, 0.0), Some(parent)));
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);
    let body = physics.bodies[&parent.index].handle;
    let [left_collider, right_collider] = [left, right].map(|part| collider_of(&physics, part));
    assert_eq!(physics.body(parent).unwrap().mass(), 2.0);

    world.remove_component::<Collider2D>(left);
    physics.step(&mut world);

    assert_eq!(physics.bodies[&parent.index].handle, body);
    assert!(physics.rapier.colliders.get(left_collider).is_none());
    let rigid = physics.body(parent).unwrap();
    assert_eq!(rigid.colliders(), &[right_collider]);
    assert_eq!(rigid.mass(), 1.0);
    physics.prepare_queries(&world);
    let hit = ray_to_the_right(&mut physics, 0.0).unwrap();
    assert_eq!(hit.entity, right);

    world.remove_component::<Collider2D>(right);
    physics.step(&mut world);
    let rigid = physics.body(parent).unwrap();
    assert!(rigid.colliders().is_empty());
    assert_eq!(rigid.mass(), 1.0, "the mass of a body with no collider");
}

#[test]
fn a_kinematic_parent_moves_its_child_collider_as_a_platform() {
    let mut world = weightless_world();
    let platform = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, platform, BodyKind::Kinematic);
    let part = spawn_part(&mut world, Transform2D::from_xy(1.0, 0.0), Some(platform));
    let pushed = spawn_part(&mut world, Transform2D::from_xy(2.0, 0.0), None);
    add_body(&mut world, pushed, BodyKind::Dynamic);
    let mut physics = PhysicsWorld2D::default();
    physics.step(&mut world);

    for step in 1..=5 {
        physics.prepare_queries(&world);
        edit(&mut world, platform).position.x = step as f32 * 0.2;
        physics.step(&mut world);
    }

    let collider = &physics.rapier.colliders[collider_of(&physics, part)];
    let handle = physics.bodies[&platform.index].handle;
    assert_eq!(collider.parent(), Some(handle));
    assert!(physics.body(platform).unwrap().linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 2.5);
}

#[test]
fn the_collider_joins_the_nearest_explicit_body_and_can_change_parent() {
    let mut world = World::new();
    let outer = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, outer, BodyKind::Static);
    let inner = spawn(&mut world, Transform2D::from_xy(4.0, 0.0), Some(outer));
    add_body(&mut world, inner, BodyKind::Static);
    let group = spawn(&mut world, Transform2D::from_xy(1.0, 0.0), Some(inner));
    let part = spawn_part(&mut world, Transform2D::from_xy(1.0, 0.0), Some(group));
    let mut physics = PhysicsWorld2D::default();

    for (owner, x) in [(inner, 6.0), (outer, 2.0)] {
        set_parent(&mut world, group, Some(owner), KeepTransform::Local).unwrap();
        physics.prepare_queries(&world);
        let collider = &physics.rapier.colliders[collider_of(&physics, part)];
        assert_eq!(collider.parent(), Some(physics.bodies[&owner.index].handle));
        assert_eq!(collider.translation().x, x);
    }
    assert!(physics.body(inner).unwrap().colliders().is_empty());
}

#[test]
fn a_scaled_rotated_part_keeps_its_relative_pose_and_updates_live_queries() {
    const PART_ANGLE: f32 = 0.5;
    const OFFSET: Vec2 = Vec2::new(0.25, -0.1);
    let mut world = World::new();
    let parent = Transform2D::from_xy(10.0, 0.0).with_rotation(0.7);
    let parent = spawn(&mut world, parent.with_scale(2.0, 3.0), None);
    add_body(&mut world, parent, BodyKind::Static);
    let part = Transform2D::from_xy(1.0, 0.0).with_rotation(PART_ANGLE);
    let part = spawn_part(&mut world, part, Some(parent));
    world.get_component_mut::<Collider2D>(part).unwrap().offset = OFFSET;

    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let handle = collider_of(&physics, part);
    let relative = |physics: &PhysicsWorld2D| {
        *physics.rapier.colliders[handle]
            .position_wrt_parent()
            .unwrap()
    };
    let first = relative(&physics);
    let check = |world: &World, physics: &PhysicsWorld2D, angle: f32| {
        assert_eq!(collider_of(physics, part), handle);
        let offset =
            Vec2::from_angle(angle + PART_ANGLE).rotate(OFFSET * axis_lengths(world, part));
        let expected = world_position(world, part) + offset;
        let actual = collider_position(physics, part);
        assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} != {expected}");
    };
    check(&world, &physics, 0.7);

    edit(&mut world, parent).rotation = -0.4;
    physics.prepare_queries(&world);
    assert_eq!(relative(&physics), first);
    check(&world, &physics, -0.4);

    edit(&mut world, part).position.x = 3.0;
    physics.prepare_queries(&world);
    check(&world, &physics, -0.4);
}

/// A group with no transform, or with only a 3D transform, stops the 2D chain.
#[test]
fn a_missing_2d_transform_stops_collider_attachment_to_ancestors() {
    for in_3d in [false, true] {
        let mut world = World::new();
        let parent = spawn(&mut world, Transform2D::from_xy(0.0, 3.0), None);
        add_body(&mut world, parent, BodyKind::Dynamic);
        let group = world.spawn();
        if in_3d {
            world.insert_component(group, Transform3D::from_xyz(0.0, 5.0, 0.0));
        }
        set_parent(&mut world, group, Some(parent), KeepTransform::Local).unwrap();
        let part = spawn_part(&mut world, Transform2D::default(), Some(group));
        let mut physics = PhysicsWorld2D::default();

        physics.step(&mut world);
        let collider = &physics.rapier.colliders[collider_of(&physics, part)];
        assert_eq!(collider.parent(), Some(physics.bodies[&part.index].handle));
        assert_eq!(collider.translation().y, 0.0, "in 3D: {in_3d}");
        assert!(physics.body(parent).unwrap().colliders().is_empty());
    }
}

#[test]
fn a_nested_body_keeps_its_collider_handle_during_rigid_ancestor_motion() {
    let mut world = World::new();
    let root = spawn(&mut world, Transform2D::from_xy(1.0, 0.0), None);
    let owner = spawn(&mut world, Transform2D::from_xy(2.0, 0.0), Some(root));
    add_body(&mut world, owner, BodyKind::Kinematic);
    let part = spawn_part(&mut world, Transform2D::from_xy(1.0, 0.0), Some(owner));
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let handle = collider_of(&physics, part);
    let relative = |physics: &PhysicsWorld2D| {
        *physics.rapier.colliders[handle]
            .position_wrt_parent()
            .unwrap()
    };
    let first = relative(&physics);

    for angle in [0.3, 0.6, 1.0] {
        *edit(&mut world, root) = Transform2D::from_xy(20.0, 30.0).with_rotation(angle);
        physics.prepare_queries(&world);
        assert_eq!(collider_of(&physics, part), handle);
        assert_eq!(relative(&physics), first);
        let expected = world_position(&world, part);
        assert!(collider_position(&physics, part).abs_diff_eq(expected, 1e-5));
    }
}

#[test]
fn a_nested_compound_keeps_world_geometry_under_a_nonuniform_ancestor() {
    const OFFSET: Vec2 = Vec2::new(0.1, -0.2);
    let mut world = World::new();
    let root = spawn(&mut world, Transform2D::default(), None);
    let owner = Transform2D::from_xy(2.0, 0.0).with_rotation(0.7);
    let owner = spawn(&mut world, owner.with_scale(0.5, 2.0), Some(root));
    add_body(&mut world, owner, BodyKind::Static);
    let part = Transform2D::from_xy(1.0, 0.0).with_rotation(0.4);
    let part = spawn_part(&mut world, part, Some(owner));
    world.get_component_mut::<Collider2D>(part).unwrap().offset = OFFSET;

    let mut physics = PhysicsWorld2D::default();
    let mut handles = Vec::new();
    for angle in [0.3, 0.8] {
        *edit(&mut world, root) = Transform2D::from_xy(3.0, 4.0)
            .with_rotation(angle)
            .with_scale(2.0, 3.0);
        physics.prepare_queries(&world);
        let handle = collider_of(&physics, part);
        handles.push(handle);

        let scale = axis_lengths(&world, part);
        let offset = Vec2::from_angle(angle + 0.7 + 0.4).rotate(OFFSET * scale);
        let expected = world_position(&world, part) + offset;
        let actual = collider_position(&physics, part);
        assert!(actual.abs_diff_eq(expected, 1e-5), "{actual} != {expected}");
        let size = physics.rapier.colliders[handle]
            .shape()
            .as_cuboid()
            .unwrap();
        let size = Vec2::from_array(size.half_extents.to_array());
        assert!(size.abs_diff_eq(scale * 0.5, 1e-5), "{size} != {scale} / 2");
    }
    assert_eq!(handles[0], handles[1]);
}
