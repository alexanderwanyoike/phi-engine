use phi_core::{Transform2D, Transform3D};

use super::{GlobalTransform2D, GlobalTransform3D};

/// A local transform kind and its world transform, so that one walk serves 2D and 3D.
pub(super) trait LocalTransform: Copy + 'static {
    type Global: Copy + From<Self> + 'static;

    /// The world transform of an entity with this local transform under `parent`.
    fn under(self, parent: &Self::Global) -> Self::Global;

    /// The local transform that gives the world transform `global` under `parent`, or under no
    /// parent. This is Bevy's `GlobalTransform::reparented_to`. `None` when `global` or `parent`
    /// has a scale of zero, or a scale so small that the matrix cannot be inverted.
    fn local_for(global: &Self::Global, parent: Option<&Self::Global>) -> Option<Self>;
}

impl LocalTransform for Transform3D {
    type Global = GlobalTransform3D;

    fn under(self, parent: &GlobalTransform3D) -> GlobalTransform3D {
        GlobalTransform3D(parent.0 * GlobalTransform3D::from(self).0)
    }

    fn local_for(global: &GlobalTransform3D, parent: Option<&GlobalTransform3D>) -> Option<Self> {
        let relative = match parent {
            Some(parent) if invertible(parent.0.matrix3.determinant()) => {
                parent.0.inverse() * global.0
            }
            Some(_) => return None,
            None => global.0,
        };
        if !invertible(relative.matrix3.determinant()) {
            return None;
        }
        let (scale, rotation, position) = relative.to_scale_rotation_translation();
        // Under a shear the axes are not at right angles, so their quaternion is not unit length.
        Some(Self {
            position,
            rotation: rotation.normalize(),
            scale,
        })
    }
}

impl LocalTransform for Transform2D {
    type Global = GlobalTransform2D;

    fn under(self, parent: &GlobalTransform2D) -> GlobalTransform2D {
        let local = GlobalTransform2D::from(self);
        GlobalTransform2D {
            affine: parent.affine * local.affine,
            z: parent.z + local.z,
        }
    }

    fn local_for(global: &GlobalTransform2D, parent: Option<&GlobalTransform2D>) -> Option<Self> {
        let relative = match parent {
            Some(parent) if invertible(parent.affine.matrix2.determinant()) => {
                parent.affine.inverse() * global.affine
            }
            Some(_) => return None,
            None => global.affine,
        };
        if !invertible(relative.matrix2.determinant()) {
            return None;
        }
        let (scale, rotation, position) = relative.to_scale_angle_translation();
        Some(Self {
            position,
            rotation,
            scale,
            z: parent.map_or(global.z, |parent| global.z - parent.z),
        })
    }
}

pub(super) fn invertible(determinant: f32) -> bool {
    determinant.is_finite() && determinant != 0.0
}
