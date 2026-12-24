use std::rc::Rc;

use phi_core::{Entity, World};

use super::{Body3DAbove, NodeParts};
use crate::hierarchy::live_children;
use crate::{ancestors, EntityNode, SceneError};

/// Checks a change of `entity` against the bodies above it and the colliders below it, as the
/// loader does for a scene. `changed` has the components of the entity after the change.
pub(crate) fn check_live_joined_bodies(
    world: &World,
    entity: Entity,
    changed: &EntityNode,
) -> Result<(), SceneError> {
    let mut above = None;
    let parents: Vec<_> = ancestors(world, entity).collect();
    for &parent in parents.iter().rev() {
        let node = EntityNode::from_entity(world, parent)?;
        above = above_children(parent, &NodeParts::new(&node), above.as_ref());
    }
    let parts = NodeParts::new(changed);
    check(entity, &parts, above.as_ref())?;
    let mut pending = vec![(entity, above_children(entity, &parts, above.as_ref()))];
    while let Some((parent, above)) = pending.pop() {
        // Without a 3D body above, a change of this entity cannot stop a collider below it.
        if above.is_none() {
            continue;
        }
        for child in live_children(world, parent) {
            let node = EntityNode::from_entity(world, child)?;
            let parts = NodeParts::new(&node);
            check(child, &parts, above.as_ref())?;
            pending.push((child, above_children(child, &parts, above.as_ref())));
        }
    }
    Ok(())
}

fn above_children(
    entity: Entity,
    parts: &NodeParts<'_>,
    above: Option<&Rc<Body3DAbove>>,
) -> Option<Rc<Body3DAbove>> {
    Body3DAbove::of_children(parts, || place(entity), above)
}

fn check(
    entity: Entity,
    parts: &NodeParts<'_>,
    above: Option<&Rc<Body3DAbove>>,
) -> Result<(), SceneError> {
    above.map_or(Ok(()), |body| body.check(parts, &place(entity)))?;
    Ok(())
}

fn place(entity: Entity) -> String {
    format!("entity {}", entity.to_u64())
}
