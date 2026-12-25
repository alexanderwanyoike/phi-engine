//! The commands that push a body on the next fixed step.

use phi_core::{Entity, Vec2, Vec3, World};

use super::{
    physics_dimension, Body, BodyImpulse2D, BodyImpulse3D, BodyImpulses2D, BodyImpulses3D,
    BodyKind, PhysicsDimension,
};
use crate::{invertible_parent_transform_2d, invertible_parent_transform_3d, SceneError};

pub(crate) fn apply_impulse_2d(
    world: &mut World,
    id: u64,
    impulse: Vec2,
    at: Option<Vec2>,
) -> Result<(), SceneError> {
    let entity = live_target(world, id)?;
    if !impulse.is_finite() {
        return Err(SceneError::ImpulseValue(id));
    }
    if at.is_some_and(|at| !at.is_finite()) {
        return Err(SceneError::ImpulsePoint(id));
    }
    if !is_dynamic(world, entity, PhysicsDimension::Two) {
        return Err(SceneError::ImpulseBody2D(id));
    }
    invertible_parent_transform_2d(world, entity).map_err(|error| SceneError::ImpulseParent {
        id,
        parent: error.parent.to_u64(),
    })?;
    let impulses = world.resource_or_default::<BodyImpulses2D>();
    impulses.0.push(BodyImpulse2D {
        entity,
        impulse,
        at,
    });
    Ok(())
}

pub(crate) fn apply_impulse_3d(
    world: &mut World,
    id: u64,
    impulse: Vec3,
    at: Option<Vec3>,
) -> Result<(), SceneError> {
    let entity = live_target(world, id)?;
    if !impulse.is_finite() {
        return Err(SceneError::ImpulseValue(id));
    }
    if at.is_some_and(|at| !at.is_finite()) {
        return Err(SceneError::ImpulsePoint(id));
    }
    if !is_dynamic(world, entity, PhysicsDimension::Three) {
        return Err(SceneError::ImpulseBody(id));
    }
    invertible_parent_transform_3d(world, entity).map_err(|error| SceneError::ImpulseParent {
        id,
        parent: error.parent.to_u64(),
    })?;
    let impulses = world.resource_or_default::<BodyImpulses3D>();
    impulses.0.push(BodyImpulse3D {
        entity,
        impulse,
        at,
    });
    Ok(())
}

fn live_target(world: &World, id: u64) -> Result<Entity, SceneError> {
    let entity = Entity::from_u64(id);
    if world.is_alive(entity) {
        Ok(entity)
    } else {
        Err(SceneError::EntityNotFound(id))
    }
}

fn is_dynamic(world: &World, entity: Entity, dimension: PhysicsDimension) -> bool {
    world
        .get_component::<Body>(entity)
        .is_some_and(|body| body.kind == BodyKind::Dynamic)
        && physics_dimension(world, entity) == Some(dimension)
}
