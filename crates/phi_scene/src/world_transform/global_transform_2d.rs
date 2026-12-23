use glam::Affine2;
use phi_core::{Entity, Transform2D};

#[derive(Debug, thiserror::Error)]
#[error("parent {parent:?} has no invertible 2D transform")]
pub struct SingularParentTransform2D {
    pub parent: Entity,
}

/// The world transform of an entity that has a `Transform2D`. Propagation stores the rendered pose.
///
/// The world `z` is the sum of the `z` values on the path from the root, as Godot's
/// `CanvasItem.z_as_relative` gives by default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalTransform2D {
    pub affine: Affine2,
    pub z: f32,
}

impl From<Transform2D> for GlobalTransform2D {
    fn from(local: Transform2D) -> Self {
        Self {
            affine: Affine2::from_scale_angle_translation(
                local.scale,
                local.rotation,
                local.position,
            ),
            z: local.z,
        }
    }
}
