use phi_core::{Entity, Transform2D, Transform3D, World};

use crate::{Body, CharacterBody, Collider2D, Collider3D};

/// The physics world that an entity is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsDimension {
    Two,
    Three,
}

/// The one physics world of `entity`, or `None` when physics ignores the entity. The loader
/// refuses both colliders, and a collider with only a transform of the other dimension.
pub fn physics_dimension(world: &World, entity: Entity) -> Option<PhysicsDimension> {
    let collider_2d = world.get_component::<Collider2D>(entity).is_some();
    let collider_3d = world.get_component::<Collider3D>(entity).is_some();
    // Physics calls this for each body in each step, so it reads a transform only when it needs it.
    let transform_2d = || world.get_component::<Transform2D>(entity).is_some();
    let transform_3d = || world.get_component::<Transform3D>(entity).is_some();
    match (collider_2d, collider_3d) {
        (true, true) => None,
        (true, false) => (transform_2d() || !transform_3d()).then_some(PhysicsDimension::Two),
        (false, true) => (transform_3d() || !transform_2d()).then_some(PhysicsDimension::Three),
        (false, false) if !has_body(world, entity) => None,
        (false, false) if transform_3d() => Some(PhysicsDimension::Three),
        (false, false) => transform_2d().then_some(PhysicsDimension::Two),
    }
}

pub(crate) fn has_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}
