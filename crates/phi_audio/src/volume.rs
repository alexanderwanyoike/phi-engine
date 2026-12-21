use serde::Serialize;
use thiserror::Error;

/// A linear volume. 1 is the level of the file. It is finite and 0 or more.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Volume(f32);

impl Volume {
    pub const FULL: Self = Self(1.0);

    /// # Errors
    /// Gives an error for a value that is not finite or is less than 0.
    pub fn new(value: f32) -> Result<Self, VolumeError> {
        if value.is_finite() && value >= 0.0 {
            Ok(Self(value))
        } else {
            Err(VolumeError(value))
        }
    }

    pub fn get(self) -> f32 {
        self.0
    }
}

impl Default for Volume {
    fn default() -> Self {
        Self::FULL
    }
}

#[derive(Debug, Error, PartialEq)]
#[error("volume needs a finite value of 0 or more, such as 0.8. It got {0}.")]
pub struct VolumeError(f32);
