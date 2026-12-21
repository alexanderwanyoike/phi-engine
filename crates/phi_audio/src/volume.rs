use serde::Serialize;

/// A linear volume. 1 is the level of the file. It is finite and 0 or more.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Volume(f32);

impl Volume {
    pub const FULL: Self = Self(1.0);

    /// Gives `None` for a value that is not finite or is less than 0.
    pub fn new(value: f32) -> Option<Self> {
        (value.is_finite() && value >= 0.0).then_some(Self(value))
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
