use crate::motor_levels::MotorLevels;

/// What the output must send to the gamepad. Each command replaces the one before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotorCommand {
    /// The first command of a mix. The output takes the active gamepad.
    Start {
        levels: MotorLevels,
        seconds: f32,
    },
    /// The mix changed. The output keeps its gamepad.
    Change {
        levels: MotorLevels,
        seconds: f32,
    },
    Stop,
}
