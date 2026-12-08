use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, world_transform_3d, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform,
};
use rapier3d::geometry::ColliderHandle;

use super::PhysicsWorld3D;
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
        .intersect_ray(&RayQuery3D {
            from: Vec3::ZERO,
            direction: Vec3::X,
            max_distance: 5.0,
            options: QueryOptions3D::default(),
        })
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
