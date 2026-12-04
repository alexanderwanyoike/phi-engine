use thiserror::Error;

/// The reason that the window surface gave no frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SurfaceFrameError {
    #[error("the surface did not give a frame in time")]
    Timeout,
    #[error("the window cannot be seen")]
    Occluded,
    #[error("the surface is out of date")]
    Outdated,
    #[error("the surface is lost")]
    Lost,
    #[error("a validation error stopped the frame")]
    Validation,
}
