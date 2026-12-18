use glam::{Affine3A, Vec3A};
use phi_scene::{GlobalTransform2D, GlobalTransform3D};

/// The world transform of an emitter in one step. A `flat` emitter is on a 2D entity, so its
/// particles use only `x` and `y`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EmitterPose {
    pub(crate) transform: Affine3A,
    pub(crate) flat: bool,
}

impl EmitterPose {
    /// The pose of an entity with no transform.
    pub(crate) const ORIGIN: Self = Self {
        transform: Affine3A::IDENTITY,
        flat: false,
    };
}

impl From<GlobalTransform3D> for EmitterPose {
    fn from(global: GlobalTransform3D) -> Self {
        Self {
            transform: global.0,
            flat: false,
        }
    }
}

/// The 2D `z` is a draw order, not a place, so the particles stay at a `z` of 0.
impl From<GlobalTransform2D> for EmitterPose {
    fn from(global: GlobalTransform2D) -> Self {
        let matrix = global.affine.matrix2;
        let translation = global.affine.translation;
        Self {
            transform: Affine3A::from_cols(
                Vec3A::new(matrix.x_axis.x, matrix.x_axis.y, 0.0),
                Vec3A::new(matrix.y_axis.x, matrix.y_axis.y, 0.0),
                Vec3A::Z,
                Vec3A::new(translation.x, translation.y, 0.0),
            ),
            flat: true,
        }
    }
}
