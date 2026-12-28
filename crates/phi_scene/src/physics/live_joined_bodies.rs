use phi_core::{Entity, World};

use super::{BodiesAbove, NodeParts};
use crate::hierarchy::live_children;
use crate::{ancestors, EntityNode, SceneError};

/// Checks a change of `entity` against the bodies above it and the colliders below it, as the
/// loader does for a scene. `changed` has the components of the entity after the change.
pub(crate) fn check_live_joined_bodies(
    world: &World,
    entity: Entity,
    changed: &EntityNode,
) -> Result<(), SceneError> {
    let mut above = BodiesAbove::default();
    let parents: Vec<_> = ancestors(world, entity).collect();
    for &parent in parents.iter().rev() {
        let node = EntityNode::from_entity(world, parent)?;
        above = above.of_children(&NodeParts::new(&node), || place(parent));
    }
    let parts = NodeParts::new(changed);
    above.check_collider(&parts, &place(entity))?;
    let mut pending = vec![(entity, above.of_children(&parts, || place(entity)))];
    while let Some((parent, above)) = pending.pop() {
        if !above.can_refuse_a_collider() {
            continue;
        }
        for child in live_children(world, parent) {
            let node = EntityNode::from_entity(world, child)?;
            let parts = NodeParts::new(&node);
            above.check_collider(&parts, &place(child))?;
            pending.push((child, above.of_children(&parts, || place(child))));
        }
    }
    Ok(())
}

fn place(entity: Entity) -> String {
    format!("entity {}", entity.to_u64())
}
