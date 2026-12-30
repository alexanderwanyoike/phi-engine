use std::time::Duration;

use phi_core::World;

use crate::logged_pulse::LoggedPulse;
use crate::motor_command::MotorCommand;
use crate::motor_levels::MotorLevels;
use crate::pulse::Pulse;
use crate::pulse_gate::PulseGate;
use crate::pulse_log::PulseLog;
use crate::state::InputState;
use crate::vibration_status::VibrationStatus;
use crate::vibration_strength::VibrationStrength;

/// The pulses that play, the status of the active gamepad and the commands for the output. It
/// has no device, so a test can check all rules with no gamepad.
#[derive(Debug, Default)]
pub struct Vibration {
    live: Vec<LivePulse>,
    pad: VibrationStatus,
    strength: VibrationStrength,
    log: PulseLog,
    /// The levels of the last command and the time that is left of it.
    sent: Option<(MotorLevels, Duration)>,
    /// The gate at the last call. A change to a gate that is not open ends all pulses.
    gate: PulseGate,
    /// The pulses ended before their time, and the gamepad still has the last command.
    stop_pending: bool,
    window_host: bool,
}

#[derive(Debug)]
struct LivePulse {
    levels: MotorLevels,
    left: Duration,
    /// The next `advance` has the time of the frame before this pulse.
    is_new: bool,
}

impl Vibration {
    /// A window host moves the pulses on with the real time and plays them on the gamepads.
    pub fn use_window_host(&mut self) {
        self.window_host = true;
    }

    pub fn uses_window_host(&self) -> bool {
        self.window_host
    }

    /// The status of the active gamepad, from the gamepad backend or a test. It is never `Off`.
    pub fn set_pad(&mut self, status: VibrationStatus) {
        self.pad = status;
    }

    /// The gamepad of the mix disconnected. Its pulses end, and it needs no command.
    pub fn pad_lost(&mut self) {
        self.live.clear();
        self.sent = None;
        self.stop_pending = false;
    }

    /// The strength of the player. The strength 0 ends all pulses, and a new strength changes
    /// the live pulses at once.
    pub fn set_strength(&mut self, strength: VibrationStrength) {
        self.strength = strength;
        if strength.get() == 0.0 {
            self.end_all();
        }
    }

    pub fn strength(&self) -> VibrationStrength {
        self.strength
    }

    /// The status of the active gamepad and the strength. A closed gate does not show in it.
    pub fn status(&self) -> VibrationStatus {
        match self.pad {
            VibrationStatus::Ready if self.strength.get() == 0.0 => VibrationStatus::Off,
            pad => pad,
        }
    }

    /// The levels of the motors now, after the strength of the player.
    pub fn motors(&self) -> MotorLevels {
        self.sent.map_or(MotorLevels::ZERO, |(levels, _)| levels)
    }

    pub fn log(&self) -> &PulseLog {
        &self.log
    }

    /// Moves the pulses on by the real time. It gives a command only when the levels change or
    /// the longest time becomes longer.
    pub fn advance(&mut self, elapsed: Duration, gate: PulseGate) -> Option<MotorCommand> {
        self.pass_gate(gate);
        if let Some((levels, left)) = self.sent {
            let left = left.saturating_sub(elapsed);
            // The effect of the last mix ended, so the next mix goes to the active gamepad.
            self.sent = (!left.is_zero()).then_some((levels, left));
        }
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

    /// The sum of the live pulses for each motor, up to 1, multiplied by the strength.
    fn mix(&self) -> MotorLevels {
        let (low, high) = self.live.iter().fold((0.0, 0.0), |(low, high), pulse| {
            (low + pulse.levels.low(), high + pulse.levels.high())
        });
        let strength = self.strength.get();
        MotorLevels::unchecked(low.min(1.0) * strength, high.min(1.0) * strength)
    }

    /// Ends all pulses before their time.
    fn end_all(&mut self) {
        self.live.clear();
        self.stop_pending |= self.sent.take().is_some();
    }

    fn pass_gate(&mut self, gate: PulseGate) {
        if gate != self.gate && gate != PulseGate::Open {
            self.end_all();
        }
        self.gate = gate;
    }

    fn play(&mut self, pulse: Pulse, gate: PulseGate, step: u64) {
        self.pass_gate(gate);
        self.log.push(LoggedPulse {
            step,
            low: pulse.levels().low(),
            high: pulse.levels().high(),
            seconds: pulse.seconds(),
            status: self.status(),
        });
        if self.status() == VibrationStatus::Ready && gate != PulseGate::Closed {
            self.live.push(LivePulse {
                levels: pulse.levels(),
                left: Duration::from_secs_f32(pulse.seconds()),
                is_new: true,
            });
        }
    }
}

/// Plays a pulse on the active gamepad. Scripts and tools start each pulse with this call. A new
/// pulse plays only if the active gamepad is ready, also during a mix.
pub fn vibrate(world: &mut World, pulse: Pulse) {
    let gate = PulseGate::of(world);
    let step = world
        .get_resource::<InputState>()
        .map_or(0, InputState::step);
    if let Some(vibration) = world.get_resource_mut::<Vibration>() {
        vibration.play(pulse, gate, step);
    }
}

/// Ends all pulses on the gamepad.
pub fn stop_vibration(world: &mut World) {
    if let Some(vibration) = world.get_resource_mut::<Vibration>() {
        vibration.end_all();
    }
}
