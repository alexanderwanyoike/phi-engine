//! Builds the scenes of the tests for parents and parts.

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{set_parent, world_transform_2d, Body, BodyKind, KeepTransform};
use rapier2d::geometry::ColliderHandle;

use super::unit_square::unit_square;
use crate::{PhysicsSettings, PhysicsWorld2D, QueryOptions2D, RayHit2D, RayQuery2D};

pub(super) fn weightless_world() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity_2d: Vec2::ZERO,
        ..Default::default()
    });
    world
}

pub(super) fn spawn(world: &mut World, transform: Transform2D, parent: Option<Entity>) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

/// An entity with a collider 1 unit wide and high, and with no body.
pub(super) fn spawn_part(
    world: &mut World,
    transform: Transform2D,
    parent: Option<Entity>,
) -> Entity {
    let entity = spawn(world, transform, parent);
    world.insert_component(entity, unit_square());
    entity
}

pub(super) fn add_body(world: &mut World, entity: Entity, kind: BodyKind) {
    world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
}

pub(super) fn edit(world: &mut World, entity: Entity) -> &mut Transform2D {
    world.get_component_mut(entity).unwrap()
}

pub(super) fn world_position(world: &World, entity: Entity) -> Vec2 {
    world_transform_2d(world, entity)
        .unwrap()
        .affine
        .translation
}

pub(super) fn collider_of(physics: &PhysicsWorld2D, entity: Entity) -> ColliderHandle {
    physics
        .rapier
        .colliders
        .iter()
        .find(|(_, collider)| collider.user_data == u128::from(entity.to_u64()))
        .expect("the entity has a collider")
        .0
}

pub(super) fn set_velocity(physics: &mut PhysicsWorld2D, entity: Entity, velocity: Vec2) {
    let handle = physics.bodies[&entity.index].handle;
    let velocity = super::dim::rapier_math::vector(velocity);
    physics.rapier.bodies[handle].set_linvel(velocity, true);
}

pub(super) fn ray_to_the_right(physics: &mut PhysicsWorld2D, y: f32) -> Option<RayHit2D> {
    physics
        .intersect_ray(
            "test",
            &RayQuery2D {
                from: Vec2::new(0.0, y),
                direction: Vec2::X,
                max_distance: 20.0,
                options: QueryOptions2D::default(),
            },
        )
        .unwrap()
}
