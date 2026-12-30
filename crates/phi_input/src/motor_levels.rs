use std::ops::RangeInclusive;

use crate::vibration_error::VibrationError;

/// The levels of the two motors of a gamepad, each from 0 to 1. `low` is the large motor and
/// `high` is the small motor.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MotorLevels {
    low: f32,
    high: f32,
}

impl MotorLevels {
    pub const ZERO: Self = Self {
        low: 0.0,
        high: 0.0,
    };
    pub const RANGE: RangeInclusive<f32> = 0.0..=1.0;

    pub fn new(low: f32, high: f32) -> Result<Self, VibrationError> {
        for level in [low, high] {
            if !Self::RANGE.contains(&level) {
                return Err(VibrationError::Level(level));
            }
        }
        Ok(Self { low, high })
    }

    /// The levels with no check. The caller keeps each level from 0 to 1.
    pub(crate) fn unchecked(low: f32, high: f32) -> Self {
        Self { low, high }
    }

    pub fn low(self) -> f32 {
        self.low
    }

    pub fn high(self) -> f32 {
        self.high
    }
}
