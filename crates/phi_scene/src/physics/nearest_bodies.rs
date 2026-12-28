use super::dimension::{DimensionParts, PhysicsDimension};

/// The nearest body above an entity in its chain of 2D transforms and in its chain of 3D
/// transforms. The physics uses the same chains when it looks for the body of a collider.
#[derive(Clone)]
pub(crate) struct NearestBodies<T> {
    in_2d: Option<T>,
    in_3d: Option<T>,
}

impl<T> Default for NearestBodies<T> {
    fn default() -> Self {
        Self {
            in_2d: None,
            in_3d: None,
        }
    }
}

impl<T: Clone> NearestBodies<T> {
    /// The bodies above the children of `node`. `body` describes the body of `node`.
    pub(crate) fn of_children(&self, node: &impl DimensionParts, body: impl FnOnce() -> T) -> Self {
        let mut nearest = if node.has_body() {
            let body = body();
            Self {
                in_2d: Some(body.clone()),
                in_3d: Some(body),
            }
        } else {
            self.clone()
        };
        if !node.has_transform(PhysicsDimension::Two) {
            nearest.in_2d = None;
        }
        if !node.has_transform(PhysicsDimension::Three) {
            nearest.in_3d = None;
        }
        nearest
    }

    pub(crate) fn in_chain(&self, dimension: PhysicsDimension) -> Option<&T> {
        match dimension {
            PhysicsDimension::Two => self.in_2d.as_ref(),
            PhysicsDimension::Three => self.in_3d.as_ref(),
        }
    }
}
