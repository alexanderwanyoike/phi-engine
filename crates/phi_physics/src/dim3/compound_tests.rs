use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, world_transform_3d, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform,
};
use rapier3d::geometry::ColliderHandle;

use crate::PhysicsWorld3D;
use crate::{PhysicsSettings, QueryOptions3D, RayQuery3D};

fn spawn(world: &mut World, position: Vec3) -> Entity {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D::from_xyz(position.x, position.y, position.z),
    );
    entity
}

fn body(world: &mut World, entity: Entity, kind: BodyKind) {
    world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
}

fn child_collider(world: &mut World, parent: Entity, position: Vec3) -> Entity {
    let child = spawn(world, position);
    world.insert_component(child, Collider3D::default());
    set_parent(world, child, Some(parent), KeepTransform::Local).unwrap();
    child
}

fn collider_for(physics: &PhysicsWorld3D, entity: Entity) -> ColliderHandle {
    physics
        .rapier
        .colliders
        .iter()
        .find(|(_, collider)| collider.user_data == u128::from(entity.to_u64()))
        .unwrap()
        .0
}

fn world_position(world: &World, entity: Entity) -> Vec3 {
    world_transform_3d(world, entity)
        .unwrap()
        .0
        .translation
        .into()
}

#[test]
fn two_child_colliders_fall_as_one_dynamic_body() {
    let mut world = World::new();
    let parent = spawn(&mut world, Vec3::new(0.0, 3.0, 0.0));
    body(&mut world, parent, BodyKind::Dynamic);
    let left = child_collider(&mut world, parent, Vec3::NEG_X);
    let right = child_collider(&mut world, parent, Vec3::X);
    let floor = spawn(&mut world, Vec3::new(0.0, -0.5, 0.0));
    world.insert_component(
        floor,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(10.0, 0.5, 10.0),
            },
            ..Default::default()
        },
    );

    let mut physics = PhysicsWorld3D::default();
    for _ in 0..180 {
        physics.step(&mut world);
    }
    let handle = physics.bodies[&parent.index].handle;
    assert_eq!(physics.rapier.bodies[handle].colliders().len(), 2);
    assert_eq!(
        physics.rapier.colliders[collider_for(&physics, left)].parent(),
        Some(handle)
    );
    assert_eq!(
        physics.rapier.colliders[collider_for(&physics, right)].parent(),
        Some(handle)
    );
    assert!(!physics.bodies.contains_key(&left.index));
    assert!(!physics.bodies.contains_key(&right.index));
    assert!((world_position(&world, parent).y - 0.5).abs() < 0.03);
    assert!((world_position(&world, left).y - world_position(&world, right).y).abs() < 0.03);
    assert_eq!(
        world.get_component::<Transform3D>(left).unwrap().position,
        Vec3::NEG_X
    );
    assert_eq!(
        world.get_component::<Transform3D>(right).unwrap().position,
        Vec3::X
    );
}

#[test]
fn removing_one_child_keeps_the_parent_and_other_collider() {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    let parent = spawn(&mut world, Vec3::ZERO);
    body(&mut world, parent, BodyKind::Dynamic);
    let left = child_collider(&mut world, parent, Vec3::NEG_X * 2.0);
    let right = child_collider(&mut world, parent, Vec3::X * 2.0);
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);
    let body_handle = physics.bodies[&parent.index].handle;
    let right_handle = collider_for(&physics, right);
    let left_handle = collider_for(&physics, left);
    assert_eq!(physics.rapier.bodies[body_handle].colliders().len(), 2);
    let two_part_mass = physics.rapier.bodies[body_handle].mass();

    world.remove_component::<Collider3D>(left);
    physics.step(&mut world);

    assert_eq!(physics.bodies[&parent.index].handle, body_handle);
    assert!(physics.rapier.colliders.get(left_handle).is_none());
    assert_eq!(collider_for(&physics, right), right_handle);
    let rigid = &physics.rapier.bodies[body_handle];
    assert_eq!(rigid.colliders(), &[right_handle]);
    assert!((rigid.mass() * 2.0 - two_part_mass).abs() < 1e-5);

    physics.prepare_queries(&world);
    let hit = physics
        .intersect_ray(
            "test",
            &RayQuery3D {
                from: Vec3::ZERO,
                direction: Vec3::X,
                max_distance: 5.0,
                options: QueryOptions3D::default(),
            },
        )
        .unwrap()
        .unwrap();
    assert_eq!(hit.entity, right);
    world.remove_component::<Collider3D>(right);
    physics.step(&mut world);
    assert_eq!(physics.rapier.bodies[body_handle].mass(), 1.0);
}

#[test]
fn a_kinematic_parent_moves_its_child_collider_as_a_platform() {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    let platform = spawn(&mut world, Vec3::ZERO);
    body(&mut world, platform, BodyKind::Kinematic);
    let child = child_collider(&mut world, platform, Vec3::X);
    let pushed = spawn(&mut world, Vec3::X * 2.0);
    body(&mut world, pushed, BodyKind::Dynamic);
    world.insert_component(pushed, Collider3D::default());
    let mut physics = PhysicsWorld3D::default();
    physics.step(&mut world);

    for step in 1..=5 {
        physics.prepare_queries(&world);
        world
            .get_component_mut::<Transform3D>(platform)
            .unwrap()
            .position
            .x = step as f32 * 0.2;
        physics.step(&mut world);
    }
    let platform_handle = physics.bodies[&platform.index].handle;
    assert_eq!(
        physics.rapier.colliders[collider_for(&physics, child)].parent(),
        Some(platform_handle)
    );
    assert!(physics.rapier.bodies[platform_handle].linvel().x > 0.0);
    assert!(world_position(&world, pushed).x > 2.5);
}

#[test]
fn the_collider_joins_the_nearest_explicit_body_and_can_change_parent() {
    let mut world = World::new();
    let outer = spawn(&mut world, Vec3::ZERO);
    body(&mut world, outer, BodyKind::Static);
    let inner = spawn(&mut world, Vec3::X * 4.0);
    body(&mut world, inner, BodyKind::Static);
    set_parent(&mut world, inner, Some(outer), KeepTransform::Local).unwrap();
    let group = spawn(&mut world, Vec3::X);
    set_parent(&mut world, group, Some(inner), KeepTransform::Local).unwrap();
    let collider = child_collider(&mut world, group, Vec3::X);
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let inner_handle = physics.bodies[&inner.index].handle;
    let outer_handle = physics.bodies[&outer.index].handle;
    let attached = collider_for(&physics, collider);
    assert_eq!(
        physics.rapier.colliders[attached].parent(),
        Some(inner_handle)
    );
    assert_eq!(physics.rapier.colliders[attached].translation().x, 6.0);

    set_parent(&mut world, group, Some(outer), KeepTransform::Local).unwrap();
    physics.prepare_queries(&world);
    let attached = collider_for(&physics, collider);
    assert_eq!(
        physics.rapier.colliders[attached].parent(),
        Some(outer_handle)
    );
    assert_eq!(physics.rapier.colliders[attached].translation().x, 2.0);
    assert!(physics.rapier.bodies[inner_handle].colliders().is_empty());
}

#[test]
fn a_scaled_rotated_part_keeps_its_relative_pose_and_updates_live_queries() {
    use phi_core::Quat;

    let mut world = World::new();
    let parent = spawn(&mut world, Vec3::new(10.0, 0.0, 0.0));
    body(&mut world, parent, BodyKind::Static);
    let initial_rotation = Quat::from_rotation_y(0.7);
    world.insert_component(
        parent,
        Transform3D::from_xyz(10.0, 0.0, 0.0)
            .with_rotation(initial_rotation)
            .with_scale(Vec3::new(2.0, 1.0, 3.0)),
    );
    let child = child_collider(&mut world, parent, Vec3::X);
    let child_rotation = Quat::from_rotation_z(0.5);
    world.insert_component(
        child,
        Transform3D::from_xyz(1.0, 0.0, 0.0).with_rotation(child_rotation),
    );
    let offset = Vec3::new(0.25, 0.0, 0.0);
    world.get_component_mut::<Collider3D>(child).unwrap().offset = offset;

    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let handle = collider_for(&physics, child);
    let initial_local_pose = *physics.rapier.colliders[handle]
        .position_wrt_parent()
        .unwrap();
    let check_pose = |world: &World, physics: &PhysicsWorld3D, rotation: Quat| {
        let global = world_transform_3d(world, child).unwrap().0;
        let scale = Vec3::new(
            global.matrix3.x_axis.length(),
            global.matrix3.y_axis.length(),
            global.matrix3.z_axis.length(),
        );
        let expected = Vec3::from(global.translation)
            + (rotation * child_rotation).normalize() * (offset * scale);
        let actual = Vec3::from_array(physics.rapier.colliders[handle].translation().to_array());
        assert!(
            actual.abs_diff_eq(expected, 1e-5),
            "{actual:?} != {expected:?}"
        );
    };
    check_pose(&world, &physics, initial_rotation);

    let new_rotation = Quat::from_rotation_y(-0.4);
    world
        .get_component_mut::<Transform3D>(parent)
        .unwrap()
        .rotation = new_rotation;
    physics.prepare_queries(&world);
    assert_eq!(collider_for(&physics, child), handle);
    assert_eq!(
        physics.rapier.colliders[handle].position_wrt_parent(),
        Some(&initial_local_pose)
    );
    check_pose(&world, &physics, new_rotation);

    world
        .get_component_mut::<Transform3D>(child)
        .unwrap()
        .position = Vec3::X * 3.0;
    physics.prepare_queries(&world);
    assert_eq!(collider_for(&physics, child), handle);
    check_pose(&world, &physics, new_rotation);
}

#[test]
fn a_missing_3d_transform_stops_collider_attachment_to_ancestors() {
    let mut world = World::new();
    let parent = spawn(&mut world, Vec3::new(0.0, 3.0, 0.0));
    body(&mut world, parent, BodyKind::Dynamic);
    let group = world.spawn();
    set_parent(&mut world, group, Some(parent), KeepTransform::Local).unwrap();
    let child = child_collider(&mut world, group, Vec3::ZERO);
    let mut physics = PhysicsWorld3D::default();

    physics.prepare_queries(&world);
    let child_handle = collider_for(&physics, child);
    assert_eq!(
        physics.rapier.colliders[child_handle].parent(),
        Some(physics.bodies[&child.index].handle)
    );
    assert!(physics.rapier.bodies[physics.bodies[&parent.index].handle]
        .colliders()
        .is_empty());
    physics.step(&mut world);
    assert_eq!(physics.rapier.colliders[child_handle].translation().y, 0.0);
}

#[test]
fn a_nested_body_keeps_its_collider_handle_during_rigid_ancestor_motion() {
    use phi_core::Quat;

    let mut world = World::new();
    let root = spawn(&mut world, Vec3::new(1.0, 0.0, 0.0));
    let owner = spawn(&mut world, Vec3::new(2.0, 0.0, 0.0));
    body(&mut world, owner, BodyKind::Kinematic);
    set_parent(&mut world, owner, Some(root), KeepTransform::Local).unwrap();
    let child = child_collider(&mut world, owner, Vec3::new(1.0, 0.0, 0.0));
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let handle = collider_for(&physics, child);
    let relative = *physics.rapier.colliders[handle]
        .position_wrt_parent()
        .unwrap();

    for angle in [0.3, 0.6, 1.0] {
        world.insert_component(
            root,
            Transform3D::from_xyz(20.0, 0.0, 30.0).with_rotation(Quat::from_rotation_y(angle)),
        );
        physics.prepare_queries(&world);
        assert_eq!(collider_for(&physics, child), handle);
        assert_eq!(
            physics.rapier.colliders[handle]
                .position_wrt_parent()
                .unwrap(),
            &relative
        );
        let actual = Vec3::from_array(physics.rapier.colliders[handle].translation().to_array());
        assert!(actual.abs_diff_eq(world_position(&world, child), 1e-5));
    }
}

#[test]
fn a_nested_compound_keeps_world_geometry_under_a_nonuniform_ancestor() {
    use phi_core::Quat;

    let mut world = World::new();
    let root = spawn(&mut world, Vec3::ZERO);
    let owner = spawn(&mut world, Vec3::new(2.0, 0.0, 0.0));
    let owner_rotation = Quat::from_rotation_x(0.7);
    world.insert_component(
        owner,
        Transform3D::from_xyz(2.0, 0.0, 0.0)
            .with_rotation(owner_rotation)
            .with_scale(Vec3::new(0.5, 1.0, 2.0)),
    );
    body(&mut world, owner, BodyKind::Static);
    set_parent(&mut world, owner, Some(root), KeepTransform::Local).unwrap();
    let child = child_collider(&mut world, owner, Vec3::X);
    let child_rotation = Quat::from_rotation_z(0.4);
    world
        .get_component_mut::<Transform3D>(child)
        .unwrap()
        .rotation = child_rotation;
    let offset = Vec3::new(0.1, -0.2, 0.3);
    world.get_component_mut::<Collider3D>(child).unwrap().offset = offset;

    let mut physics = PhysicsWorld3D::default();
    let mut old_handle = None;
    for angle in [0.3, 0.8] {
        let root_rotation = Quat::from_rotation_y(angle);
        world.insert_component(
            root,
            Transform3D::from_xyz(3.0, 4.0, 5.0)
                .with_scale(Vec3::new(2.0, 3.0, 4.0))
                .with_rotation(root_rotation),
        );
        physics.prepare_queries(&world);
        let handle = collider_for(&physics, child);
        if let Some(old_handle) = old_handle {
            assert_eq!(handle, old_handle);
        }
        old_handle = Some(handle);
        let global = world_transform_3d(&world, child).unwrap().0;
        let scale = Vec3::new(
            global.matrix3.x_axis.length(),
            global.matrix3.y_axis.length(),
            global.matrix3.z_axis.length(),
        );
        let expected = Vec3::from(global.translation)
            + (root_rotation * owner_rotation * child_rotation).normalize() * (offset * scale);
        let collider = &physics.rapier.colliders[handle];
        let actual = Vec3::from_array(collider.translation().to_array());
        assert!(
            actual.abs_diff_eq(expected, 1e-5),
            "{actual:?} != {expected:?}"
        );
        let size = Vec3::from_array(
            collider
                .shape()
                .as_cuboid()
                .unwrap()
                .half_extents
                .to_array(),
        );
        assert!(
            size.abs_diff_eq(scale * 0.5, 1e-5),
            "{size:?} != {scale:?}/2"
        );
    }
}
