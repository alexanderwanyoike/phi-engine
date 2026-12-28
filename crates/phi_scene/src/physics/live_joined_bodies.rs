use phi_core::{Entity, World};

use super::dimension::{has_body, DimensionParts};
use super::{physics_dimension, BodiesAbove, NodeParts};
use crate::hierarchy::{live_children, live_parent};
use crate::{ancestors, EntityNode, SceneError};

/// Checks a change of `entity` against the bodies above it, and against the colliders and joints
/// below it, as the loader does for a scene. `changed` has the components of the entity after the
/// change.
pub(crate) fn check_live_joined_bodies(
    world: &World,
    entity: Entity,
    changed: &EntityNode,
) -> Result<(), SceneError> {
    let parent = live_parent(world, entity);
    let above = live_bodies_above_children(world, parent)?;
    let parts = NodeParts::new(changed);
    above.check_collider(&parts, &place(entity))?;
    check_changed_joints(world, entity, &parts, &above)?;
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

/// Checks the joint of `entity` and the joints that join it, if the change adds or removes a body or
/// gives it another dimension. Other changes stay legal for a joint that lost its other body in a
/// running game.
fn check_changed_joints(
    world: &World,
    entity: Entity,
    changed: &NodeParts<'_>,
    above: &BodiesAbove,
) -> Result<(), SceneError> {
    if has_body(world, entity) == changed.has_body()
        && physics_dimension(world, entity) == changed.dimension()
    {
        return Ok(());
    }
    above.check_joint(changed, &place(entity))?;
    // A joint below another body joins that body, so the search stops there.
    let mut pending = vec![(entity, above.of_children(changed, || place(entity)))];
    while let Some((parent, above)) = pending.pop() {
        for child in live_children(world, parent) {
            let node = EntityNode::from_entity(world, child)?;
            let parts = NodeParts::new(&node);
            if parts.has_body() {
                above.check_joint(&parts, &place(child))?;
            } else {
                pending.push((child, above.of_children(&parts, || place(child))));
            }
        }
    }
    Ok(())
}

/// The bodies above the children of `parent`, or above a root.
pub(crate) fn live_bodies_above_children(
    world: &World,
    parent: Option<Entity>,
) -> Result<BodiesAbove, SceneError> {
    let Some(parent) = parent else {
        return Ok(BodiesAbove::default());
    };
    let mut path: Vec<_> = std::iter::once(parent)
        .chain(ancestors(world, parent))
        .collect();
    path.reverse();
    path.into_iter()
        .try_fold(BodiesAbove::default(), |above, entity| {
            let node = EntityNode::from_entity(world, entity)?;
            Ok(above.of_children(&NodeParts::new(&node), || place(entity)))
        })
}

fn place(entity: Entity) -> String {
    format!("entity {}", entity.to_u64())
}
