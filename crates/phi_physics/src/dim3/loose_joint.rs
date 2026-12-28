use phi_core::{Entity, World};
use phi_scene::{Body, CharacterBody};

use super::joined_dimension::entity_path;

/// The loader and the commands refuse a joint without its two bodies. A new parent or Rust code can
/// make it in a running game.
pub(crate) fn loose_joint_warning(world: &World, entity: Entity) -> String {
    let (reason, advice) = if has_body(world, entity) {
        ("no 3D body is above it", "Put the entity below a 3D body")
    } else {
        ("the entity has no body", "Add a body")
    };
    format!(
        "The joint of \"{}\" (entity {}) has no effect, because {reason}. {advice}, or \
         remove the joint",
        entity_path(world, entity),
        entity.to_u64(),
    )
}

pub(crate) fn has_body(world: &World, entity: Entity) -> bool {
    world.get_component::<Body>(entity).is_some()
        || world.get_component::<CharacterBody>(entity).is_some()
}
