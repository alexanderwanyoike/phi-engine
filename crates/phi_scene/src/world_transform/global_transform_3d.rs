use glam::Affine3A;
use phi_core::{Entity, Transform3D};

#[derive(Debug, thiserror::Error)]
#[error("parent {parent:?} has no invertible 3D transform")]
pub struct SingularParentTransform3D {
    pub parent: Entity,
}

/// The world transform of an entity that has a `Transform3D`. Propagation stores the rendered pose.
///
/// It is an affine matrix, as Bevy's `GlobalTransform` is (see the credit in
/// `world_transform.rs`), so a rotated child of a parent with a non-uniform scale gets its shear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform3D(pub Affine3A);

impl From<Transform3D> for GlobalTransform3D {
    fn from(local: Transform3D) -> Self {
        Self(Affine3A::from_scale_rotation_translation(
            local.scale,
            local.rotation,
            local.position,
        ))
    }
}
