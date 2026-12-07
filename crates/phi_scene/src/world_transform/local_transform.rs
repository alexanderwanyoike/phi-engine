use phi_core::{Transform2D, Transform3D};

use super::{GlobalTransform2D, GlobalTransform3D};

/// A local transform kind and its world transform, so that one walk serves 2D and 3D.
pub(super) trait LocalTransform: Copy + 'static {
    type Global: Copy + From<Self> + 'static;

    /// The world transform of an entity with this local transform under `parent`.
    fn under(self, parent: &Self::Global) -> Self::Global;
}

impl LocalTransform for Transform3D {
    type Global = GlobalTransform3D;

    fn under(self, parent: &GlobalTransform3D) -> GlobalTransform3D {
        GlobalTransform3D(parent.0 * GlobalTransform3D::from(self).0)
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
}
