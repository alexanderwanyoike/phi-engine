use phi_core::{Mat4, Vec4};
use phi_scene::{ClipPlane, ClipPlaneError};

use crate::Camera3DDesc;

/// The equation of an oblique near plane in camera space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewClipPlane(Vec4);

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum ClipProjectionError {
    #[error(transparent)]
    Plane(#[from] ClipPlaneError),
    #[error("the clip plane in view space is not finite")]
    NonFinitePlane,
    #[error("the camera must be on the clipped side of the clip plane")]
    CameraSide,
    #[error("the camera projection is not invertible")]
    InvalidProjection,
    #[error("the clip plane is outside the view before its far plane")]
    OutsideFrustum,
}

impl ViewClipPlane {
    /// Moves a world plane into the space of the camera.
    ///
    /// # Errors
    /// Returns an error if the plane is invalid or the camera is on its retained side.
    pub fn from_world(
        plane: ClipPlane,
        camera: &Camera3DDesc,
    ) -> Result<Self, ClipProjectionError> {
        let view = camera.view();
        let normal = view.transform_vector3(plane.unit_normal()?);
        let point = view.transform_point3(plane.point);
        let equation = normal.extend(-normal.dot(point));
        if !equation.is_finite() {
            return Err(ClipProjectionError::NonFinitePlane);
        }
        if equation.w >= 0.0 {
            return Err(ClipProjectionError::CameraSide);
        }
        Ok(Self(equation))
    }

    pub(crate) fn apply(self, mut projection: Mat4) -> Result<Mat4, ClipProjectionError> {
        let determinant = projection.determinant();
        if !determinant.is_finite() || determinant == 0.0 {
            return Err(ClipProjectionError::InvalidProjection);
        }
        // Lengyel 2005, equation 7, and Bevy 0.20.0 projection.rs (MIT or Apache 2.0).
        // Phi has depth 0 at the near plane and 1 at the finite far plane.
        // Row 3 must be the scaled plane, with z = w at the opposite far corner.
        let corner = Vec4::new(self.0.x.signum(), self.0.y.signum(), 1.0, 1.0);
        let q = projection.inverse() * corner;
        let denominator = self.0.dot(q);
        if !denominator.is_finite() || denominator <= 0.0 {
            return Err(ClipProjectionError::OutsideFrustum);
        }
        let row = self.0 / denominator;
        if !row.is_finite() {
            return Err(ClipProjectionError::InvalidProjection);
        }
        projection.x_axis.z = row.x;
        projection.y_axis.z = row.y;
        projection.z_axis.z = row.z;
        projection.w_axis.z = row.w;
        Ok(projection)
    }
}
