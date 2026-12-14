use phi_core::Vec3;
use serde::{Deserialize, Serialize};

/// A world-space plane. The normal points into the part of the world to draw.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClipPlane {
    pub point: Vec3,
    pub normal: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum ClipPlaneError {
    #[error("clip_plane.point must have finite coordinates, such as [0, 0, 0]. It is {0:?}")]
    Point(Vec3),
    #[error("clip_plane.normal must be a finite nonzero vector, such as [0, 0, -1]. It is {0:?}")]
    Normal(Vec3),
}

impl ClipPlane {
    /// Checks the plane and gives a unit normal without changing the stored values.
    ///
    /// # Errors
    /// Returns an error for a non-finite point or a zero or non-finite normal.
    pub fn unit_normal(self) -> Result<Vec3, ClipPlaneError> {
        if !self.point.is_finite() {
            return Err(ClipPlaneError::Point(self.point));
        }
        let scale = self.normal.abs().max_element();
        if !self.normal.is_finite() || scale == 0.0 {
            return Err(ClipPlaneError::Normal(self.normal));
        }
        // Rescale first so that the length cannot overflow or underflow.
        Ok((self.normal / scale).normalize())
    }
}
