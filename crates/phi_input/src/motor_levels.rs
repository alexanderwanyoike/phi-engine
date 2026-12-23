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

    pub fn new(low: f32, high: f32) -> Result<Self, VibrationError> {
        for level in [low, high] {
            if !(0.0..=1.0).contains(&level) {
                return Err(VibrationError::Level(level));
            }
        }
        Ok(Self { low, high })
    }

    /// The levels with each value limited to the range from 0 to 1.
    pub(crate) fn clamped(low: f32, high: f32) -> Self {
        Self {
            low: low.clamp(0.0, 1.0),
            high: high.clamp(0.0, 1.0),
        }
    }

    pub fn low(self) -> f32 {
        self.low
    }

    pub fn high(self) -> f32 {
        self.high
    }
}
