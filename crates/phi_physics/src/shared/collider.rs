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
        .collision_groups(
            match collision_groups(&data.layers, data.mask.as_deref(), layers) {
                Ok(groups) => groups,
                Err(name) => {
                    tracing::warn!(?entity, name, "collider has an unknown collision layer");
                    InteractionGroups::none()
                }
            },
        )
        // The entity link follows bevy_rapier (Apache-2.0).
        .user_data(u128::from(entity.to_u64()));
    Some(match mass {
        Some(mass) => collider.mass(mass),
        None => collider.density(data.density),
    })
}

/// The groups of a collider or a soft body with the layer names `own` and the mask `mask`. No
/// layers is the first layer, and no mask touches all layers. `Err` names an unknown layer.
pub(crate) fn collision_groups<'a>(
    own: &'a [String],
    mask: Option<&'a [String]>,
    layers: &CollisionLayerNames,
) -> Result<InteractionGroups, &'a str> {
    let memberships = if own.is_empty() {
        Group::GROUP_1
    } else {
        Group::from_bits_retain(layers.bits(own)?)
    };
    let filter = match mask {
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
