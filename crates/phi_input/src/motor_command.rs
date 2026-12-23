use crate::motor_levels::MotorLevels;

/// What the output must send to the gamepad. Each command replaces the one before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MotorCommand {
    /// The first command of a mix. The output takes the active gamepad. After a stop and a new
    /// pulse in the same update, `advance` gives only `Start` and no `Stop`. So if the gamepad of
    /// the mix before is a different one, the output must stop it first, or it keeps its effect.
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
