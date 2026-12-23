use std::time::Duration;

use phi_core::World;

use crate::motor_command::MotorCommand;
use crate::motor_levels::MotorLevels;
use crate::pulse::Pulse;
use crate::pulse_gate::PulseGate;
use crate::vibration_status::VibrationStatus;

/// The pulses that play, the status of the active gamepad and the commands for the output. It
/// has no device, so a test can check all rules with no gamepad.
#[derive(Debug, Default)]
pub struct Vibration {
    live: Vec<LivePulse>,
    pad: VibrationStatus,
    /// The levels of the last command and the time that is left of it.
    sent: Option<(MotorLevels, Duration)>,
    /// The pulses ended before their time, and the gamepad still has the last command.
    stop_pending: bool,
}

#[derive(Debug)]
struct LivePulse {
    levels: MotorLevels,
    left: Duration,
    /// The next `advance` has the time of the frame before this pulse.
    is_new: bool,
}

impl Vibration {
    /// The status of the active gamepad, from the gamepad backend or a test. It is never `Off`.
    pub fn set_pad(&mut self, status: VibrationStatus) {
        self.pad = status;
    }

    /// Moves the pulses on by the real time. It gives a command only when the levels change or
    /// the longest time becomes longer.
    pub fn advance(&mut self, elapsed: Duration, _gate: PulseGate) -> Option<MotorCommand> {
        for pulse in &mut self.live {
            if pulse.is_new {
                pulse.is_new = false;
            } else {
                pulse.left = pulse.left.saturating_sub(elapsed);
            }
        }
        self.live.retain(|pulse| !pulse.left.is_zero());
        let stop_pending = std::mem::take(&mut self.stop_pending);
        let Some(longest) = self.live.iter().map(|pulse| pulse.left).max() else {
            // After a natural end, the effect on the gamepad ends at the same time.
            self.sent = None;
            return stop_pending.then_some(MotorCommand::Stop);
        };
        let levels = self.mix();
        let command = match self.sent {
            None => Some(MotorCommand::Start {
                levels,
                seconds: longest.as_secs_f32(),
            }),
            Some((sent, left)) => {
                let left = left.saturating_sub(elapsed);
                self.sent = Some((sent, left));
                (sent != levels || longest > left).then_some(MotorCommand::Change {
                    levels,
                    seconds: longest.as_secs_f32(),
                })
            }
        };
        if command.is_some() {
            self.sent = Some((levels, longest));
        }
        command
    }

    /// The sum of the live pulses for each motor, up to 1.
    fn mix(&self) -> MotorLevels {
        let (low, high) = self.live.iter().fold((0.0, 0.0), |(low, high), pulse| {
            (low + pulse.levels.low(), high + pulse.levels.high())
        });
        MotorLevels::clamped(low, high)
    }

    /// Ends all pulses before their time.
    fn end_all(&mut self) {
        self.live.clear();
        self.stop_pending |= self.sent.take().is_some();
    }

    fn play(&mut self, pulse: Pulse) {
        if self.pad == VibrationStatus::Ready {
            self.live.push(LivePulse {
                levels: pulse.levels(),
                left: Duration::from_secs_f32(pulse.seconds()),
                is_new: true,
            });
        }
    }
}

/// Plays a pulse on the active gamepad. Scripts and tools start each pulse with this call.
pub fn vibrate(world: &mut World, pulse: Pulse) {
    if let Some(vibration) = world.get_resource_mut::<Vibration>() {
        vibration.play(pulse);
    }
}

/// Ends all pulses on the gamepad.
pub fn stop_vibration(world: &mut World) {
    if let Some(vibration) = world.get_resource_mut::<Vibration>() {
        vibration.end_all();
    }
}
