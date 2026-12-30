use phi_core::{Entity, World};
use phi_scene::Body;

use crate::body_above::{walk, BodyAbove};

/// The body that a piece goes with in a teleport: the first dynamic body or character body at
/// the anchor or above it, past the kinematic and fixed bodies. With no such body, the nearest
/// body.
pub(crate) fn followed_body(world: &World, anchor: Entity) -> Option<Entity> {
    BodyAbove::of(world, anchor)
        .map(BodyAbove::entity)
        .or_else(|| {
            walk(world, anchor).find(|&entity| world.get_component::<Body>(entity).is_some())
        })
}
