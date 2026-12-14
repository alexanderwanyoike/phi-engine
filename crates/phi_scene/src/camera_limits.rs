use serde::Serialize;

/// Main camera command limits sent to scripts in the view snapshot.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct CameraLimits {
    pub min_half_height: f32,
    pub min_fov: f32,
    pub max_fov: f32,
}

pub const CAMERA_LIMITS: CameraLimits = CameraLimits {
    min_half_height: 0.5,
    min_fov: 15.0,
    max_fov: 110.0,
};

#[derive(Debug, thiserror::Error)]
pub enum CameraLimitError {
    #[error("half_height needs a finite value of at least {min}, such as 12. It got {0}.", min = CAMERA_LIMITS.min_half_height)]
    HalfHeight(f32),
    #[error("fov_y_degrees needs a value from {min} to {max}, such as 50. It got {0}.", min = CAMERA_LIMITS.min_fov, max = CAMERA_LIMITS.max_fov)]
    FieldOfView(f32),
}

impl CameraLimits {
    pub(crate) fn half_height(self, value: f32) -> Result<f32, CameraLimitError> {
        if value.is_finite() && value >= self.min_half_height {
            Ok(value)
        } else {
            Err(CameraLimitError::HalfHeight(value))
        }
    }

    pub(crate) fn field_of_view(self, value: f32) -> Result<f32, CameraLimitError> {
        if (self.min_fov..=self.max_fov).contains(&value) {
            Ok(value)
        } else {
            Err(CameraLimitError::FieldOfView(value))
        }
    }
}
