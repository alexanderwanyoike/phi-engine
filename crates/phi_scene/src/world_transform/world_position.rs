use phi_core::{Entity, Transform2D, Transform3D, Vec2, Vec3, World};
use serde::{Deserialize, Serialize};

use crate::hierarchy::{live_parent, HierarchyError, TransformKind};

use super::local_transform::invertible;
use super::{world_transform_2d, world_transform_3d};

/// The new world position for a transform, serialized as two or three coordinates.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WorldPosition {
    TwoD(Vec2),
    ThreeD(Vec3),
}

/// Moves an entity in 2D. The local rotation, scale and `z` stay as they were.
pub fn set_world_position_2d(
    world: &mut World,
    entity: Entity,
    position: Vec2,
) -> Result<(), HierarchyError> {
    let kind = TransformKind::TwoD;
    check_position::<Transform2D>(world, entity, kind, position.is_finite())?;
    let mut local = position;
    if let Some(parent) = live_parent(world, entity) {
        if let Some(global) = world_transform_2d(world, parent) {
            let error = || HierarchyError::SingularParent {
                id: parent.to_u64(),
                kind,
            };
            if !invertible(global.affine.matrix2.determinant()) {
                return Err(error());
            }
            local = global.affine.inverse().transform_point2(position);
            if !local.is_finite() {
                return Err(error());
            }
        }
    }
    world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position = local;
    Ok(())
}

/// Moves an entity in 3D. The local rotation and scale stay as they were.
pub fn set_world_position_3d(
    world: &mut World,
    entity: Entity,
    position: Vec3,
) -> Result<(), HierarchyError> {
    let kind = TransformKind::ThreeD;
    check_position::<Transform3D>(world, entity, kind, position.is_finite())?;
    let mut local = position;
    if let Some(parent) = live_parent(world, entity) {
        if let Some(global) = world_transform_3d(world, parent) {
            let error = || HierarchyError::SingularParent {
                id: parent.to_u64(),
                kind,
            };
            if !invertible(global.0.matrix3.determinant()) {
                return Err(error());
            }
            local = global.0.inverse().transform_point3(position);
            if !local.is_finite() {
                return Err(error());
            }
        }
    }
    world
        .get_component_mut::<Transform3D>(entity)
        .unwrap()
        .position = local;
    Ok(())
}

fn check_position<T: 'static>(
    world: &World,
    entity: Entity,
    kind: TransformKind,
    finite: bool,
) -> Result<(), HierarchyError> {
    let id = entity.to_u64();
    if !world.is_alive(entity) {
        return Err(HierarchyError::EntityNotFound(id));
    }
    if world.get_component::<T>(entity).is_none() {
        return Err(HierarchyError::NoTransform { id, kind });
    }
    if !finite {
        return Err(HierarchyError::NonFinitePosition { id, kind });
    }
    Ok(())
}
