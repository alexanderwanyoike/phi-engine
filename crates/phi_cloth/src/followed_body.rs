use phi_core::{Entity, Transform3D, World};
use phi_scene::{ancestors, Body, BodyKind, CharacterBody};

/// The body that a piece goes with in a teleport: the first dynamic body or character body at
/// the anchor or above it, past the kinematic and fixed bodies, which go with the entity above
/// them. With no such body, the nearest body.
pub(crate) fn followed_body(world: &World, anchor: Entity) -> Option<Entity> {
    let mut nearest = None;
    let walk = std::iter::once(anchor).chain(ancestors(world, anchor));
    for entity in walk.take_while(|&entity| world.get_component::<Transform3D>(entity).is_some()) {
        if world.get_component::<CharacterBody>(entity).is_some() {
            return Some(entity);
        }
        if let Some(body) = world.get_component::<Body>(entity) {
            if body.kind == BodyKind::Dynamic {
                return Some(entity);
            }
            nearest.get_or_insert(entity);
        }
    }
    nearest
}
