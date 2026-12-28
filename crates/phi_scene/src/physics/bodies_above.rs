use std::rc::Rc;

use phi_core::Name;

use super::dimension::{DimensionParts, LiveEntity, PhysicsDimension};
use super::nearest_bodies::NearestBodies;
use super::node_parts::NodeParts;
use super::ScenePhysicsError;
use crate::{PrefabDocument, PrefabInstanceNode, SceneNode};

/// The bodies above a node that a collider without its own body wants to join.
#[derive(Clone, Default)]
pub(crate) struct BodiesAbove(NearestBodies<Rc<BodyAbove>>);

struct BodyAbove {
    dimension: Option<PhysicsDimension>,
    name: Option<String>,
    place: String,
    transform_3d_source: &'static str,
    has_collider_3d: bool,
}

impl BodiesAbove {
    pub(crate) fn of_children(&self, node: &NodeParts<'_>, place: impl Fn() -> String) -> Self {
        Self(self.0.of_children(node, || {
            Rc::new(BodyAbove {
                dimension: node.dimension(),
                name: node.entity.name.clone(),
                place: place(),
                transform_3d_source: node.transform_3d_source(),
                has_collider_3d: node.has_collider_3d(),
            })
        }))
    }

    /// The bodies above the children of the live entity `node`. It reads only the physics parts,
    /// because an entity made in Rust code can have no file form.
    pub(super) fn of_live_children(&self, node: &LiveEntity<'_>, place: String) -> Self {
        Self(self.0.of_children(node, || {
            Rc::new(BodyAbove {
                dimension: node.dimension(),
                name: node
                    .world
                    .get_component::<Name>(node.entity)
                    .map(|name| name.0.clone()),
                place,
                transform_3d_source: "the 3D body",
                has_collider_3d: node.has_collider_3d(),
            })
        }))
    }

    /// If a collider below can be in the wrong physics world for the body that it wants to join.
    pub(crate) fn can_refuse_a_collider(&self) -> bool {
        self.body_of_other_dimension(PhysicsDimension::Two)
            .or(self.body_of_other_dimension(PhysicsDimension::Three))
            .is_some()
    }

    /// # Errors
    /// Refuses a collider that wants to join a body of the other physics world.
    pub(crate) fn check_collider(
        &self,
        node: &NodeParts<'_>,
        path: &str,
    ) -> Result<(), ScenePhysicsError> {
        if node.has_body() {
            return Ok(());
        }
        if node.has_collider_2d() {
            if let Some(body) = self.body_of_other_dimension(PhysicsDimension::Two) {
                return Err(body.refusal_of_2d_collider(node, path));
            }
        }
        if node.has_collider_3d() {
            if let Some(body) = self.body_of_other_dimension(PhysicsDimension::Three) {
                return Err(body.refusal_of_3d_collider(node, path));
            }
        }
        Ok(())
    }

    /// # Errors
    /// Refuses the joint of a node without a body of the same physics world above it.
    pub(crate) fn check_joint(
        &self,
        node: &NodeParts<'_>,
        path: &str,
    ) -> Result<(), ScenePhysicsError> {
        match (&node.entity.joint, node.dimension()) {
            (Some(_), Some(dimension)) => self.check_joint_of(dimension, path),
            _ => Ok(()),
        }
    }

    /// # Errors
    /// Refuses a joint of a body in `dimension` without a body of the same physics world above it.
    pub(super) fn check_joint_of(
        &self,
        dimension: PhysicsDimension,
        path: &str,
    ) -> Result<(), ScenePhysicsError> {
        let above = self.0.in_chain(dimension).map(|body| body.dimension);
        check_joined_dimension(dimension, above)
            .map_err(|message| ScenePhysicsError::new(path, "joint", message))
    }

    /// Checks the collider and the joint of an entity.
    pub(crate) fn check(&self, node: &NodeParts<'_>, path: &str) -> Result<(), ScenePhysicsError> {
        self.check_collider(node, path)?;
        self.check_joint(node, path)
    }

    /// The nearest body in the chain of `dimension`, if it is in the other physics world.
    fn body_of_other_dimension(&self, dimension: PhysicsDimension) -> Option<&BodyAbove> {
        self.0
            .in_chain(dimension)
            .map(Rc::as_ref)
            .filter(|body| body.dimension.is_some_and(|found| found != dimension))
    }
}

/// Checks the two bodies of a joint. `above` holds the dimension of the nearest body above, if there
/// is one.
fn check_joined_dimension(
    own: PhysicsDimension,
    above: Option<Option<PhysicsDimension>>,
) -> Result<(), &'static str> {
    match (own, above) {
        (_, None) => Err("a joint needs a body on an entity above it"),
        (PhysicsDimension::Three, Some(Some(PhysicsDimension::Two))) => Err(
            "the body above is in 2D physics and this body is in 3D physics. A joint needs two \
             bodies of the same dimension",
        ),
        (PhysicsDimension::Two, Some(Some(PhysicsDimension::Three))) => Err(
            "the body above is in 3D physics and this body is in 2D physics. A joint needs two \
             bodies of the same dimension",
        ),
        _ => Ok(()),
    }
}

impl BodyAbove {
    fn refusal_of_2d_collider(&self, node: &NodeParts<'_>, path: &str) -> ScenePhysicsError {
        let collider = collider_name(node);
        let change = if self.has_collider_3d {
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
                self.transform_3d_source,
            ),
        )
    }

    fn refusal_of_3d_collider(&self, node: &NodeParts<'_>, path: &str) -> ScenePhysicsError {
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

/// Runs `check` on each entity of a prefab file, or of the prefab as a scene places it at the given
/// path. `above` holds the bodies of the scene above the placement.
pub(crate) fn check_prefab_bodies(
    prefab: &PrefabDocument,
    placement: Option<(&PrefabInstanceNode, &str)>,
    above: &BodiesAbove,
    check: impl Fn(&BodiesAbove, &NodeParts<'_>, &str) -> Result<(), ScenePhysicsError>,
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
        check(above, &parts, &node.path)?;
        let place = || match placement {
            Some((_, path)) => format!("{} of the prefab at {path}", node.path),
            None => node.path.clone(),
        };
        let children = above.of_children(&parts, place);
        above_children.push(children);
    }
    Ok(())
}
