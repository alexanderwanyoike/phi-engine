use phi_core::{Entity, Transform3D, World};

use crate::{Body, CharacterBody, Collider2D, Collider3D};

/// The physics world that an entity is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsDimension {
    Two,
    Three,
}

/// The one physics world of `entity`, or `None` when physics ignores the entity.
pub fn physics_dimension(world: &World, entity: Entity) -> Option<PhysicsDimension> {
    if world.get_component::<Collider2D>(entity).is_some() {
        return None;
    }
    let is_3d = world.get_component::<Collider3D>(entity).is_some()
        || (has_body(world, entity) && world.get_component::<Transform3D>(entity).is_some());
    is_3d.then_some(PhysicsDimension::Three)
}

pub(crate) fn has_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}
