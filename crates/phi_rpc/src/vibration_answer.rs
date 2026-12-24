use phi_input::{LoggedPulse, MotorLevels, Vibration, VibrationStatus};
use serde::Serialize;

/// The state of the vibration, for an agent.
#[derive(Serialize)]
pub(crate) struct VibrationAnswer {
    status: VibrationStatus,
    /// The levels now, after the strength of the player.
    motors: Levels,
    /// The last pulses, oldest first, with the levels before the strength of the player.
    pulses: Vec<PulseAnswer>,
}

#[derive(Serialize)]
struct Levels {
    low: f32,
    high: f32,
}

#[derive(Serialize)]
struct PulseAnswer {
    step: u64,
    low: f32,
    high: f32,
    seconds: f32,
    status: VibrationStatus,
}

impl From<&Vibration> for VibrationAnswer {
    fn from(vibration: &Vibration) -> Self {
        Self {
            status: vibration.status(),
            motors: Levels::from(vibration.motors()),
            pulses: vibration.log().iter().map(PulseAnswer::from).collect(),
        }
    }
}

impl From<MotorLevels> for Levels {
    fn from(levels: MotorLevels) -> Self {
        Self {
            low: levels.low(),
            high: levels.high(),
        }
    }
}

impl From<&LoggedPulse> for PulseAnswer {
    fn from(pulse: &LoggedPulse) -> Self {
        Self {
            step: pulse.step,
            low: pulse.low,
            high: pulse.high,
            seconds: pulse.seconds,
            status: pulse.status,
        }
    }
}
