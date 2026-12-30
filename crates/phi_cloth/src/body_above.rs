use phi_core::{Entity, Transform3D, World};
use phi_scene::{ancestors, Body, BodyKind, CharacterBody};

/// The first dynamic body or character body at an entity or above it. The walk passes the
/// kinematic and fixed bodies, because they go with the entity above them (HLDD 7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BodyAbove {
    Dynamic(Entity),
    Character(Entity),
}

impl BodyAbove {
    pub(crate) fn of(world: &World, from: Entity) -> Option<Self> {
        walk(world, from).find_map(|entity| {
            if world.get_component::<CharacterBody>(entity).is_some() {
                return Some(Self::Character(entity));
            }
            let body = world.get_component::<Body>(entity)?;
            (body.kind == BodyKind::Dynamic).then_some(Self::Dynamic(entity))
        })
    }

    pub(crate) fn entity(self) -> Entity {
        match self {
            Self::Dynamic(entity) | Self::Character(entity) => entity,
        }
    }
}

/// `from` and each entity above it with a 3D transform.
pub(crate) fn walk(world: &World, from: Entity) -> impl Iterator<Item = Entity> + '_ {
    std::iter::once(from)
        .chain(ancestors(world, from))
        .take_while(|&entity| world.get_component::<Transform3D>(entity).is_some())
}
