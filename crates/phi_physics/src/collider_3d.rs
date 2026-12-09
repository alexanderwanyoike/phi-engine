use phi_core::{Entity, Vec3};
use phi_scene::{Collider3D, ColliderShape3D, CollisionLayerNames};
use rapier3d::geometry::{
    ActiveCollisionTypes, ColliderBuilder, Group, InteractionGroups, InteractionTestMode,
    SharedShape,
};
use rapier3d::pipeline::ActiveEvents;

use crate::rapier_math::vector;

pub(crate) fn collider(
    entity: Entity,
    data: &Collider3D,
    scale: Vec3,
    layers: &CollisionLayerNames,
) -> ColliderBuilder {
    let shape = ColliderBuilder::new(shape_3d(&data.shape, scale));
    let shape = if data.sensor {
        shape
            .active_collision_types(ActiveCollisionTypes::all())
            .active_events(ActiveEvents::COLLISION_EVENTS)
    } else {
        shape
    };
    shape
        .translation(vector(data.offset * scale))
        .sensor(data.sensor)
        .friction(data.friction)
        .restitution(data.restitution)
        .density(data.density)
        .collision_groups(match collision_groups(data, layers) {
            Ok(groups) => groups,
            Err(name) => {
                tracing::warn!(?entity, name, "collider has an unknown collision layer");
                InteractionGroups::none()
            }
        })
        // The entity link follows bevy_rapier (Apache-2.0).
        .user_data(u128::from(entity.to_u64()))
}

pub(crate) fn shape_3d(shape: &ColliderShape3D, scale: Vec3) -> SharedShape {
    let size = scale.abs();
    let horizontal = size.x.max(size.z);
    match *shape {
        ColliderShape3D::Box { half_extents } => {
            let half = half_extents * size;
            SharedShape::cuboid(half.x, half.y, half.z)
        }
        ColliderShape3D::Sphere { radius } => SharedShape::ball(radius * size.max_element()),
        ColliderShape3D::Capsule { radius, height } => {
            let radius = radius * horizontal;
            SharedShape::capsule_y((height * size.y * 0.5 - radius).max(0.0), radius)
        }
        ColliderShape3D::Cylinder { radius, height } => {
            SharedShape::cylinder(height * size.y * 0.5, radius * horizontal)
        }
    }
}

fn collision_groups<'a>(
    data: &'a Collider3D,
    layers: &CollisionLayerNames,
) -> Result<InteractionGroups, &'a str> {
    let memberships = if data.layers.is_empty() {
        Group::GROUP_1
    } else {
        Group::from_bits_retain(layers.bits(&data.layers)?)
    };
    let filter = match &data.mask {
        Some(mask) => Group::from_bits_retain(layers.bits(mask)?),
        None => Group::ALL,
    };
    // The symmetric layer rule follows Rapier's And mode (Apache 2.0).
    Ok(InteractionGroups::new(
        memberships,
        filter,
        InteractionTestMode::And,
    ))
}
