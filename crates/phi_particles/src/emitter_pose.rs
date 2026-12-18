use glam::{Affine3A, Vec3A};
use phi_scene::{
    GlobalTransform2D, GlobalTransform3D, ParticleDrawKind, ParticlePlace, ParticleQuadKind,
};

/// The world transform of an emitter in one step. A `flat` emitter is on a 2D entity, so its
/// particles use only `x` and `y`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct EmitterPose {
    pub(crate) transform: Affine3A,
    pub(crate) flat: bool,
    /// The draw order of a 2D entity.
    pub(crate) z: f32,
}

impl EmitterPose {
    /// The pose of an entity with no transform.
    pub(crate) const ORIGIN: Self = Self {
        transform: Affine3A::IDENTITY,
        flat: false,
        z: 0.0,
    };

    /// The uniform scale with the same area (2D) or volume (3D) as the transform, because a
    /// particle has one size.
    pub(crate) fn size_scale(&self) -> f32 {
        let matrix = self.transform.matrix3;
        if self.flat {
            (matrix.x_axis.x * matrix.y_axis.y - matrix.x_axis.y * matrix.y_axis.x)
                .abs()
                .sqrt()
        } else {
            libm::cbrtf(matrix.determinant().abs())
        }
    }

    /// The rotation of a 2D entity in radians, and 0 for a 3D entity.
    pub(crate) fn turn(&self) -> f32 {
        let x_axis = self.transform.matrix3.x_axis;
        if self.flat {
            libm::atan2f(x_axis.y, x_axis.x)
        } else {
            0.0
        }
    }

    /// The quad of each particle of a draw. A 2D quad lies in the screen plane, so a flat 2D
    /// draw is a billboard.
    pub(crate) fn quad_kind(&self, draw: ParticleDrawKind) -> ParticleQuadKind {
        match draw {
            ParticleDrawKind::Velocity { .. } => ParticleQuadKind::Velocity,
            ParticleDrawKind::Flat if !self.flat => ParticleQuadKind::Flat {
                x: self.transform.matrix3.x_axis.normalize_or_zero().into(),
                y: self.transform.matrix3.y_axis.normalize_or_zero().into(),
            },
            ParticleDrawKind::Ribbon => ParticleQuadKind::Ribbon,
            ParticleDrawKind::Billboard | ParticleDrawKind::Flat => ParticleQuadKind::Billboard,
        }
    }

    pub(crate) fn place(&self) -> ParticlePlace {
        if self.flat {
            ParticlePlace::TwoD { z: self.z }
        } else {
            ParticlePlace::ThreeD {
                centre: self.transform.translation.into(),
            }
        }
    }
}

impl From<GlobalTransform3D> for EmitterPose {
    fn from(global: GlobalTransform3D) -> Self {
        Self {
            transform: global.0,
            flat: false,
            z: 0.0,
        }
    }
}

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
            z: global.z,
        }
    }
}
