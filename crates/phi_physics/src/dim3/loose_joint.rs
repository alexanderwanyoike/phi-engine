use phi_core::{Entity, World};

use super::compound_colliders::explicit_body;
use super::joined_dimension::entity_path;

/// The loader and the commands refuse a joint without its two bodies. A new parent or Rust code can
/// make it in a running game.
pub(crate) fn loose_joint_warning(world: &World, entity: Entity) -> String {
    let (reason, advice) = if explicit_body(world, entity) {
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
