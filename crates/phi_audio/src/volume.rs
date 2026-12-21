use serde::{Deserialize, Serialize};

/// A linear volume. 1 is the level of the file.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Volume(f32);

impl Volume {
    pub const FULL: Self = Self(1.0);
}

impl Default for Volume {
    fn default() -> Self {
        Self::FULL
    }
}
