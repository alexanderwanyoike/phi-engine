use phi_core::Entity;
use phi_scene::CollisionLayerNames;

use super::dim::rapier::geometry::{
    ActiveCollisionTypes, ColliderBuilder, Group, InteractionGroups, InteractionTestMode,
};
use super::dim::rapier::pipeline::ActiveEvents;
use super::dim::{self, Collider, Vect};

/// `None` if the shape does not exist at this scale. The entity then has no collider. A `mass`
/// replaces `data.density`.
pub(crate) fn collider(
    entity: Entity,
    data: &Collider,
    mass: Option<f32>,
    scale: Vect,
    layers: &CollisionLayerNames,
) -> Option<ColliderBuilder> {
    let shape = ColliderBuilder::new(dim::shape(&data.shape, scale)?);
    let shape = if data.sensor {
        shape
            .active_collision_types(ActiveCollisionTypes::all())
            .active_events(ActiveEvents::COLLISION_EVENTS)
    } else if data.contact_events {
        shape.active_events(ActiveEvents::COLLISION_EVENTS)
    } else {
        shape
    };
    let collider = shape
        .sensor(data.sensor)
        .friction(data.friction)
        .restitution(data.restitution)
        .collision_groups(match collision_groups(data, layers) {
            Ok(groups) => groups,
            Err(name) => {
                tracing::warn!(?entity, name, "collider has an unknown collision layer");
                InteractionGroups::none()
            }
        })
        // The entity link follows bevy_rapier (Apache-2.0).
        .user_data(u128::from(entity.to_u64()));
    Some(match mass {
        Some(mass) => collider.mass(mass),
        None => collider.density(data.density),
    })
}

fn collision_groups<'a>(
    data: &'a Collider,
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
