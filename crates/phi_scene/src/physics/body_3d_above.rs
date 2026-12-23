use std::rc::Rc;

use super::dimension::{DimensionParts, PhysicsDimension};
use super::node_parts::NodeParts;
use super::ScenePhysicsError;
use crate::SceneNode;

/// The 3D body that is the nearest body above a node in its chain of 2D transforms. A 2D collider
/// without its own body wants to join the nearest body, but it cannot join a 3D body.
pub(crate) struct Body3DAbove {
    name: Option<String>,
    place: String,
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
        let remove = if self.has_collider {
            "transform3d and collider3d"
        } else {
            "transform3d"
        };
        Err(ScenePhysicsError::new(
            path,
            "collider2d",
            format!(
                "the 2D collider{collider} cannot join the 3D body{} ({}). Give the collider its \
                 own body, or remove {remove} from the 3D body",
                quoted(&self.name),
                self.place,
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
