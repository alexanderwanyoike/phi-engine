use std::rc::Rc;

use super::dimension::{DimensionParts, PhysicsDimension};
use super::node_parts::NodeParts;
use super::ScenePhysicsError;
use crate::{PrefabDocument, PrefabInstanceNode, SceneNode};

/// The 3D body that is the nearest body above a node in its chain of 2D transforms. A 2D collider
/// without its own body wants to join the nearest body, but it cannot join a 3D body.
pub(crate) struct Body3DAbove {
    name: Option<String>,
    place: String,
    transform_source: &'static str,
    has_collider: bool,
}

impl Body3DAbove {
    /// The 3D body above the children of `node`. The physics uses the same chain when it looks for
    /// the body of a collider.
    pub(crate) fn of_children(
        node: &NodeParts<'_>,
        place: impl FnOnce() -> String,
        above: Option<&Rc<Self>>,
    ) -> Option<Rc<Self>> {
        if !node.has_transform_2d() {
            return None;
        }
        if !node.has_body() {
            return above.cloned();
        }
        (node.dimension() == Some(PhysicsDimension::Three)).then(|| {
            Rc::new(Self {
                name: node.entity.name.clone(),
                place: place(),
                transform_source: node.transform_3d_source(),
                has_collider: node.has_collider_3d(),
            })
        })
    }

    /// # Errors
    /// Refuses a 2D collider that wants to join this body.
    pub(crate) fn check(&self, node: &NodeParts<'_>, path: &str) -> Result<(), ScenePhysicsError> {
        if !node.has_collider_2d() || node.has_body() {
            return Ok(());
        }
        let quoted = |name: &Option<String>| {
            name.as_ref()
                .map_or_else(String::new, |name| format!(" \"{name}\""))
        };
        let collider = match quoted(&node.entity.name) {
            name if name.is_empty() => name,
            name => format!(" of{name}"),
        };
        let change = if self.has_collider {
            " and change its collider3d to a collider2d"
        } else {
            ""
        };
        Err(ScenePhysicsError::new(
            path,
            "collider2d",
            format!(
                "the 2D collider{collider} cannot join the 3D body{} ({}). Give the collider its \
                 own body, or remove transform3d from {}{change}",
                quoted(&self.name),
                self.place,
                self.transform_source,
            ),
        ))
    }
}

/// Visits the nodes of a scene depth-first, with their JSON paths and the 3D bodies above them.
pub(crate) fn visit_with_body_above<Error>(
    nodes: &[SceneNode],
    mut visit: impl FnMut(&SceneNode, &str, Option<&Rc<Body3DAbove>>) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut pending: Vec<_> = nodes
        .iter()
        .enumerate()
        .rev()
        .map(|(index, node)| (node, format!("entities[{index}]"), None))
        .collect();
    while let Some((node, path, above)) = pending.pop() {
        visit(node, &path, above.as_ref())?;
        let SceneNode::Entity(entity) = node else {
            continue;
        };
        let above =
            Body3DAbove::of_children(&NodeParts::new(entity), || path.clone(), above.as_ref());
        pending.extend(
            entity
                .children
                .iter()
                .enumerate()
                .rev()
                .map(|(index, child)| (child, format!("{path}.children[{index}]"), above.clone())),
        );
    }
    Ok(())
}

/// Checks a prefab file, or the prefab as a scene places it at the given path. `above` is the 3D
/// body of the scene above the placement.
pub(crate) fn check_prefab_bodies(
    prefab: &PrefabDocument,
    placement: Option<(&PrefabInstanceNode, &str)>,
    above: Option<&Rc<Body3DAbove>>,
) -> Result<(), ScenePhysicsError> {
    let mut above_children: Vec<Option<Rc<Body3DAbove>>> = Vec::new();
    for node in prefab.nodes() {
        let above = match node.parent_index {
            Some(parent) => above_children[parent].as_ref(),
            None => above,
        };
        let Some(entity) = node.node.as_entity() else {
            above_children.push(None);
            continue;
        };
        let parts = match (node.parent_index, placement) {
            (None, Some((instance, _))) => NodeParts::placed(entity, instance),
            _ => NodeParts::new(entity),
        };
        if let Some(body) = above {
            body.check(&parts, &node.path)?;
        }
        let place = || match placement {
            Some((_, path)) => format!("{} of the prefab at {path}", node.path),
            None => node.path.clone(),
        };
        let above = Body3DAbove::of_children(&parts, place, above);
        above_children.push(above);
    }
    Ok(())
}
