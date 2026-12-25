use std::rc::Rc;

use super::dimension::{DimensionParts, PhysicsDimension};
use super::node_parts::NodeParts;
use super::ScenePhysicsError;
use crate::{PrefabDocument, PrefabInstanceNode, SceneNode};

/// The bodies above a node that a collider without its own body wants to join, when the physics
/// of the collider cannot join them.
#[derive(Clone, Default)]
pub(crate) struct BodiesAbove {
    /// The 3D body that is the nearest body above in the chain of 2D transforms.
    for_2d: Option<Rc<Body3D>>,
    /// The 2D body that is the nearest body above in the chain of 3D transforms.
    for_3d: Option<Rc<Body2D>>,
}

/// A 3D body that a 2D collider without its own body wants to join.
struct Body3D {
    name: Option<String>,
    place: String,
    transform_source: &'static str,
    has_collider: bool,
}

/// A 2D body with a 3D transform, that a 3D collider without its own body wants to join.
struct Body2D {
    name: Option<String>,
    place: String,
}

impl BodiesAbove {
    /// The bodies above the children of `node`. The physics uses the same chain when it looks for
    /// the body of a collider.
    pub(crate) fn of_children(&self, node: &NodeParts<'_>, place: impl Fn() -> String) -> Self {
        Self {
            for_2d: body_3d_for_children(node, &place, self.for_2d.as_ref()),
            for_3d: body_2d_for_children(node, &place, self.for_3d.as_ref()),
        }
    }

    /// Without a body above, a node cannot stop a collider below it.
    pub(crate) fn is_empty(&self) -> bool {
        self.for_2d.is_none() && self.for_3d.is_none()
    }

    /// # Errors
    /// Refuses a collider that wants to join a body of the other physics world.
    pub(crate) fn check(&self, node: &NodeParts<'_>, path: &str) -> Result<(), ScenePhysicsError> {
        if node.has_body() {
            return Ok(());
        }
        match (&self.for_2d, &self.for_3d) {
            (Some(body), _) if node.has_collider_2d() => Err(body.refusal(node, path)),
            (_, Some(body)) if node.has_collider_3d() => Err(body.refusal(node, path)),
            _ => Ok(()),
        }
    }
}

fn body_3d_for_children(
    node: &NodeParts<'_>,
    place: impl Fn() -> String,
    above: Option<&Rc<Body3D>>,
) -> Option<Rc<Body3D>> {
    if !node.has_transform_2d() {
        return None;
    }
    if !node.has_body() {
        return above.cloned();
    }
    (node.dimension() == Some(PhysicsDimension::Three)).then(|| {
        Rc::new(Body3D {
            name: node.entity.name.clone(),
            place: place(),
            transform_source: node.transform_3d_source(),
            has_collider: node.has_collider_3d(),
        })
    })
}

fn body_2d_for_children(
    node: &NodeParts<'_>,
    place: impl Fn() -> String,
    above: Option<&Rc<Body2D>>,
) -> Option<Rc<Body2D>> {
    if !node.has_transform_3d() {
        return None;
    }
    if !node.has_body() {
        return above.cloned();
    }
    (node.dimension() == Some(PhysicsDimension::Two)).then(|| {
        Rc::new(Body2D {
            name: node.entity.name.clone(),
            place: place(),
        })
    })
}

impl Body3D {
    fn refusal(&self, node: &NodeParts<'_>, path: &str) -> ScenePhysicsError {
        let collider = collider_name(node);
        let change = if self.has_collider {
            " and change its collider3d to a collider2d"
        } else {
            ""
        };
        ScenePhysicsError::new(
            path,
            "collider2d",
            format!(
                "the 2D collider{collider} cannot join the 3D body{} ({}). Give the collider its \
                 own body, or remove transform3d from {}{change}",
                quoted(&self.name),
                self.place,
                self.transform_source,
            ),
        )
    }
}

impl Body2D {
    fn refusal(&self, node: &NodeParts<'_>, path: &str) -> ScenePhysicsError {
        ScenePhysicsError::new(
            path,
            "collider3d",
            format!(
                "the 3D collider{} cannot join the 2D body{} ({}). Give the collider its own \
                 body, or move it below a 3D body",
                collider_name(node),
                quoted(&self.name),
                self.place,
            ),
        )
    }
}

fn collider_name(node: &NodeParts<'_>) -> String {
    match quoted(&node.entity.name) {
        name if name.is_empty() => name,
        name => format!(" of{name}"),
    }
}

fn quoted(name: &Option<String>) -> String {
    name.as_ref()
        .map_or_else(String::new, |name| format!(" \"{name}\""))
}

/// Visits the nodes of a scene depth-first, with their JSON paths and the bodies above them.
pub(crate) fn visit_with_body_above<Error>(
    nodes: &[SceneNode],
    mut visit: impl FnMut(&SceneNode, &str, &BodiesAbove) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut pending: Vec<_> = nodes
        .iter()
        .enumerate()
        .rev()
        .map(|(index, node)| (node, format!("entities[{index}]"), BodiesAbove::default()))
        .collect();
    while let Some((node, path, above)) = pending.pop() {
        visit(node, &path, &above)?;
        let SceneNode::Entity(entity) = node else {
            continue;
        };
        let above = above.of_children(&NodeParts::new(entity), || path.clone());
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

/// Checks a prefab file, or the prefab as a scene places it at the given path. `above` holds the
/// bodies of the scene above the placement.
pub(crate) fn check_prefab_bodies(
    prefab: &PrefabDocument,
    placement: Option<(&PrefabInstanceNode, &str)>,
    above: &BodiesAbove,
) -> Result<(), ScenePhysicsError> {
    let mut above_children: Vec<BodiesAbove> = Vec::new();
    for node in prefab.nodes() {
        let above = match node.parent_index {
            Some(parent) => &above_children[parent],
            None => above,
        };
        let Some(entity) = node.node.as_entity() else {
            above_children.push(BodiesAbove::default());
            continue;
        };
        let parts = match (node.parent_index, placement) {
            (None, Some((instance, _))) => NodeParts::placed(entity, instance),
            _ => NodeParts::new(entity),
        };
        above.check(&parts, &node.path)?;
        let place = || match placement {
            Some((_, path)) => format!("{} of the prefab at {path}", node.path),
            None => node.path.clone(),
        };
        let children = above.of_children(&parts, place);
        above_children.push(children);
    }
    Ok(())
}
