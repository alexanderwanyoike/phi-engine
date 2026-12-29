use phi_core::{Entity, World};

use super::compound_colliders::explicit_body;
use super::dim::DIMENSION_NAME;
use super::joined_dimension::entity_path;

/// The loader and the commands refuse a joint without its two bodies. A new parent or Rust code can
/// make it in a running game.
pub(crate) fn loose_joint_warning(world: &World, entity: Entity) -> String {
    let (reason, advice) = if explicit_body(world, entity) {
        (
            format!("no {DIMENSION_NAME} body is above it"),
            format!("Put the entity below a {DIMENSION_NAME} body"),
        )
    } else {
        ("the entity has no body".into(), "Add a body".into())
    };
    format!(
        "The joint of \"{}\" (entity {}) has no effect, because {reason}. {advice}, or \
         remove the joint",
        entity_path(world, entity),
        entity.to_u64(),
    )
}
