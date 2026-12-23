use phi_core::{Entity, Vec3};
use phi_scene::{Collider3D, CollisionLayerNames};

use crate::dim::rapier::geometry::{
    ActiveCollisionTypes, ColliderBuilder, Group, InteractionGroups, InteractionTestMode,
};
use crate::dim::rapier::pipeline::ActiveEvents;
use crate::dim::shapes::shape_3d;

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
