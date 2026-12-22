use serde::Serialize;
use thiserror::Error;

/// A fade time in seconds. It is finite and 0 or more. 0 changes the volume at once.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(transparent)]
pub struct FadeSeconds(f32);

impl FadeSeconds {
    pub const ZERO: Self = Self(0.0);

    /// # Errors
    /// Gives an error for a value that is not finite or is less than 0.
    pub fn new(value: f32) -> Result<Self, FadeSecondsError> {
        if value.is_finite() && value >= 0.0 {
            Ok(Self(value))
        } else {
            Err(FadeSecondsError(value))
        }
    }

    pub fn get(self) -> f32 {
        self.0
    }
}

#[derive(Debug, Error, PartialEq)]
#[error("fadeSeconds needs a finite value of 0 or more, such as 0.5. It got {0}.")]
pub struct FadeSecondsError(f32);
