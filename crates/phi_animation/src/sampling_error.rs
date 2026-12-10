use thiserror::Error;

/// A keyframe curve cannot supply a valid pose at the requested time.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SamplingError {
    #[error("animation key times and values do not describe a valid curve")]
    InvalidKeys,
    #[error("animation sample time must be finite")]
    InvalidTime,
    #[error("animation produced a nonfinite vector")]
    NonfiniteVector,
    #[error("animation produced an invalid rotation")]
    InvalidRotation,
}
