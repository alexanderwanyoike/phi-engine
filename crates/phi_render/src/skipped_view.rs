use phi_core::Entity;
use phi_scene::{RenderTextureId, TextureCameraError};

use crate::ClipProjectionError;

/// A camera that cannot supply a view. The target keeps its last picture.
#[derive(Debug, Clone, Copy)]
pub struct SkippedView {
    pub entity: Entity,
    pub target: RenderTextureId,
    pub order: i32,
    pub kind: TextureCameraKind,
    pub reason: ViewSkip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureCameraKind {
    TwoD,
    ThreeD,
}

/// Use the cause as the key, because the invalid values can change each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ViewSkip {
    #[error("inactive camera")]
    Inactive,
    #[error("the camera needs a transform3d")]
    MissingTransform3D,
    #[error("the camera needs a transform2d")]
    MissingTransform2D,
    #[error("the camera needs independent forward and up axes")]
    InvalidAxes,
    #[error("clipping distances need 0 < near < far")]
    ClipDistances,
    #[error("field of view must be between 0 and 180 degrees")]
    FieldOfView,
    #[error("half_height must be finite and above 0")]
    HalfHeight,
    #[error("the camera projection is invalid")]
    InvalidProjection,
    #[error("the clip plane needs a finite point and a nonzero finite normal")]
    InvalidPlane,
    #[error("the camera must be on the clipped side of the clip plane")]
    CameraSide,
    #[error("the clip plane is outside the view before its far plane")]
    OutsideFrustum,
}

impl From<TextureCameraError> for ViewSkip {
    fn from(error: TextureCameraError) -> Self {
        match error {
            TextureCameraError::FieldOfView(_) => Self::FieldOfView,
            TextureCameraError::HalfHeight(_) => Self::HalfHeight,
            TextureCameraError::ClipDistances { .. } => Self::ClipDistances,
            TextureCameraError::ClipPlane(_) => Self::InvalidPlane,
            _ => Self::InvalidProjection,
        }
    }
}

impl From<ClipProjectionError> for ViewSkip {
    fn from(error: ClipProjectionError) -> Self {
        match error {
            ClipProjectionError::CameraSide => Self::CameraSide,
            ClipProjectionError::OutsideFrustum => Self::OutsideFrustum,
            ClipProjectionError::InvalidProjection => Self::InvalidProjection,
            ClipProjectionError::NonFinitePlane | ClipProjectionError::Plane(_) => {
                Self::InvalidPlane
            }
        }
    }
}
