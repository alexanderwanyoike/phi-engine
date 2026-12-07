use phi_core::{Transform2D, Transform3D};

use super::{GlobalTransform2D, GlobalTransform3D};

/// A local transform kind and its world transform, so that one walk serves 2D and 3D.
pub(super) trait LocalTransform: Copy + 'static {
    type Global: Copy + From<Self> + 'static;

    /// The world transform of an entity with this local transform under `parent`.
    fn under(self, parent: &Self::Global) -> Self::Global;

    /// The local transform that gives the world transform `global` under `parent`, or under no
    /// parent. This is Bevy's `GlobalTransform::reparented_to`.
    fn reparented(global: &Self::Global, parent: Option<&Self::Global>) -> Self;
}

impl LocalTransform for Transform3D {
    type Global = GlobalTransform3D;

    fn under(self, parent: &GlobalTransform3D) -> GlobalTransform3D {
        GlobalTransform3D(parent.0 * GlobalTransform3D::from(self).0)
    }

    fn reparented(global: &GlobalTransform3D, parent: Option<&GlobalTransform3D>) -> Self {
        let relative = parent.map_or(global.0, |parent| parent.0.inverse() * global.0);
        let (scale, rotation, position) = relative.to_scale_rotation_translation();
        Self {
            position,
            rotation,
            scale,
        }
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

    fn reparented(global: &GlobalTransform2D, parent: Option<&GlobalTransform2D>) -> Self {
        let relative = parent.map_or(global.affine, |parent| {
            parent.affine.inverse() * global.affine
        });
        let (scale, rotation, position) = relative.to_scale_angle_translation();
        Self {
            position,
            rotation,
            scale,
            z: parent.map_or(global.z, |parent| global.z - parent.z),
        }
    }
}
