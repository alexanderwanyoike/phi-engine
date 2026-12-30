use std::ops::RangeInclusive;

use crate::vibration_error::VibrationError;

/// The strength of all vibration, from 0 (off) to 1. The player selects it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VibrationStrength(f32);

impl VibrationStrength {
    pub const FULL: Self = Self(1.0);
    pub const RANGE: RangeInclusive<f32> = 0.0..=1.0;

    pub fn new(strength: f32) -> Result<Self, VibrationError> {
        if Self::RANGE.contains(&strength) {
            Ok(Self(strength))
        } else {
            Err(VibrationError::Strength(strength))
        }
    }

    pub fn get(self) -> f32 {
        self.0
    }
}

impl Default for VibrationStrength {
    fn default() -> Self {
        Self::FULL
    }
}
