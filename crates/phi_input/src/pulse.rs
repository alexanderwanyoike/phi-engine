use crate::motor_levels::MotorLevels;
use crate::vibration_error::VibrationError;

/// One vibration of the gamepad: the levels of the two motors and the time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pulse {
    levels: MotorLevels,
    seconds: f32,
}

impl Pulse {
    /// The longest pulse. The W3C draft of the Gamepad API recommends this limit.
    pub const MAX_SECONDS: f32 = 5.0;

    pub fn new(levels: MotorLevels, seconds: f32) -> Result<Self, VibrationError> {
        if !(seconds > 0.0 && seconds <= Self::MAX_SECONDS) {
            return Err(VibrationError::Seconds(seconds));
        }
        Ok(Self { levels, seconds })
    }

    pub fn levels(self) -> MotorLevels {
        self.levels
    }

    pub fn seconds(self) -> f32 {
        self.seconds
    }
}
