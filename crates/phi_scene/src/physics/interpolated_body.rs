use phi_core::{Entity, World};

use super::dimension::{has_body, physics_dimension, PhysicsDimension};
use crate::{
    Body, BodyKind, CharacterBody, ChildOf, InterpolatedPose2D, InterpolatedPose3D, Joint,
};

/// Root 2D physics bodies, including ones that scripts can change to a moving kind.
pub fn has_root_body_2d(world: &World, entity: Entity) -> bool {
    has_root_body(world, entity, PhysicsDimension::Two)
}

/// Root 3D physics bodies, including ones that scripts can change to a moving kind.
pub fn has_root_body_3d(world: &World, entity: Entity) -> bool {
    has_root_body(world, entity, PhysicsDimension::Three)
}

/// The 2D bodies that the physics plugin interpolates: root bodies and joined bodies.
pub fn has_interpolated_body_2d(world: &World, entity: Entity) -> bool {
    is_free(world, entity) && can_render_interpolated_body_2d(world, entity)
}

/// The 3D bodies that the physics plugin interpolates: root bodies and joined bodies.
pub fn has_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    is_free(world, entity) && can_render_interpolated_body_3d(world, entity)
}

pub(crate) fn can_render_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    has_moving_body(world, entity, PhysicsDimension::Three)
}

pub(crate) fn can_render_interpolated_body_2d(world: &World, entity: Entity) -> bool {
    has_moving_body(world, entity, PhysicsDimension::Two)
}

/// Removes the pose history of a body that no longer moves, so that the picture shows its transform.
pub(crate) fn remove_unused_poses(world: &mut World, entity: Entity) {
    if !has_interpolated_body_2d(world, entity) {
        world.remove_component::<InterpolatedPose2D>(entity);
    }
    if !has_interpolated_body_3d(world, entity) {
        world.remove_component::<InterpolatedPose3D>(entity);
    }
}

fn has_root_body(world: &World, entity: Entity, dimension: PhysicsDimension) -> bool {
    is_root(world, entity)
        && has_body(world, entity)
        && physics_dimension(world, entity) == Some(dimension)
}

fn is_root(world: &World, entity: Entity) -> bool {
    world.get_component::<ChildOf>(entity).is_none()
}

/// A body that the physics moves on its own: a root body, or a dynamic body on an enabled joint.
/// The pose history of a body with a parent is local, so the parent blends first.
fn is_free(world: &World, entity: Entity) -> bool {
    is_root(world, entity)
        || (world
            .get_component::<Body>(entity)
            .is_some_and(|body| body.kind == BodyKind::Dynamic)
            && world
                .get_component::<Joint>(entity)
                .is_some_and(|joint| joint.enabled))
}

fn has_moving_body(world: &World, entity: Entity, dimension: PhysicsDimension) -> bool {
    let moves = world
        .get_component::<Body>(entity)
        .is_some_and(|body| body.kind != BodyKind::Static)
        || world.get_component::<CharacterBody>(entity).is_some();
    moves && physics_dimension(world, entity) == Some(dimension)
}
