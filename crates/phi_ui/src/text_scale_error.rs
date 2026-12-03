use thiserror::Error;

/// A text scale that the player cannot select.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
#[error("the text scale must be from 1 to 2, not {0}")]
pub struct TextScaleError(pub f32);
