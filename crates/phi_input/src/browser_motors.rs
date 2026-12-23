use crate::motor_command::MotorCommand;
use crate::motor_levels::MotorLevels;
use crate::vibration_status::VibrationStatus;

/// A connected gamepad of a page, as `navigator.getGamepads()` gives it.
pub(crate) struct BrowserPad<A> {
    pub(crate) index: u32,
    pub(crate) timestamp: f64,
    /// `vibrationActuator`, which is `null` for a pad with no motors.
    pub(crate) actuator: Option<A>,
    /// True when the `effects` of the actuator have `dual-rumble`, or when the actuator has no
    /// list, as older browsers give it.
    pub(crate) dual_rumble: bool,
}

/// The Gamepad API of a page. A test gives a fake, so that it reads no real pad.
pub(crate) trait BrowserPads {
    type Actuator;

    /// False when the browser has no `Gamepad.prototype.vibrationActuator`.
    fn has_vibration(&self) -> bool;

    fn connected(&self) -> Vec<BrowserPad<Self::Actuator>>;

    /// Plays `dual-rumble` with these levels for this time. It replaces the effect that plays.
    fn play(&self, actuator: &Self::Actuator, levels: MotorLevels, milliseconds: f64);

    /// Stops the effect that plays.
    fn reset(&self, actuator: &Self::Actuator);
}

/// Plays the commands of `Vibration` on the gamepads of a page.
pub(crate) struct BrowserMotors<P: BrowserPads> {
    pads: P,
    /// The pad of the last mix. A mix stays on it until the mix ends.
    mix: Option<Mix<P::Actuator>>,
}

struct Mix<A> {
    index: u32,
    actuator: A,
}

impl<P: BrowserPads> BrowserMotors<P> {
    pub(crate) fn new(pads: P) -> Self {
        Self { pads, mix: None }
    }

    pub(crate) fn status(&self) -> VibrationStatus {
        if !self.pads.has_vibration() {
            return VibrationStatus::Unsupported;
        }
        match self.newest() {
            None => VibrationStatus::NoGamepad,
            Some(BrowserPad { actuator: None, .. }) => VibrationStatus::NoMotors,
            Some(BrowserPad {
                dual_rumble: false, ..
            }) => VibrationStatus::Unsupported,
            Some(_) => VibrationStatus::Ready,
        }
    }

    pub(crate) fn apply(&mut self, command: MotorCommand) {
        match command {
            MotorCommand::Start { levels, seconds } => {
                let target = self.newest().and_then(|pad| match pad {
                    BrowserPad {
                        actuator: Some(actuator),
                        dual_rumble: true,
                        index,
                        ..
                    } => Some(Mix { index, actuator }),
                    _ => None,
                });
                if let Some(old) = self.mix.take() {
                    if target.as_ref().is_none_or(|mix| mix.index != old.index) {
                        self.pads.reset(&old.actuator);
                    }
                }
                if let Some(mix) = target {
                    self.pads.play(&mix.actuator, levels, milliseconds(seconds));
                    self.mix = Some(mix);
                }
            }
            MotorCommand::Change { levels, seconds } => {
                if let Some(mix) = &self.mix {
                    self.pads.play(&mix.actuator, levels, milliseconds(seconds));
                }
            }
            MotorCommand::Stop => {
                if let Some(mix) = self.mix.take() {
                    self.pads.reset(&mix.actuator);
                }
            }
        }
    }

    /// True while a mix can still play on its pad, also after the mix ended at its time.
    pub(crate) fn holds_mix(&self) -> bool {
        self.mix.is_some()
    }

    /// True one time after the pad of the mix disconnected.
    pub(crate) fn take_lost(&mut self) -> bool {
        let Some(mix) = &self.mix else {
            return false;
        };
        let lost = !self
            .pads
            .connected()
            .iter()
            .any(|pad| pad.index == mix.index);
        if lost {
            self.mix = None;
        }
        lost
    }

    /// The connected pad with the newest `timestamp`.
    fn newest(&self) -> Option<BrowserPad<P::Actuator>> {
        self.pads
            .connected()
            .into_iter()
            .max_by(|a, b| a.timestamp.total_cmp(&b.timestamp))
    }
}

fn milliseconds(seconds: f32) -> f64 {
    (f64::from(seconds) * 1000.0).round()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::{BrowserMotors, BrowserPad, BrowserPads};
    use crate::motor_command::MotorCommand;
    use crate::motor_levels::MotorLevels;
    use crate::vibration_status::VibrationStatus;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Call {
        Play(u32, f32, f32, f64),
        Reset(u32),
    }

    /// The actuator of a fake pad is the index of its pad.
    #[derive(Default)]
    struct FakePads {
        no_vibration: bool,
        pads: Vec<FakePad>,
        calls: RefCell<Vec<Call>>,
    }

    #[derive(Clone, Copy)]
    struct FakePad {
        index: u32,
        timestamp: f64,
        actuator: bool,
        dual_rumble: bool,
    }

    fn pad(index: u32, timestamp: f64) -> FakePad {
        FakePad {
            index,
            timestamp,
            actuator: true,
            dual_rumble: true,
        }
    }

    impl BrowserPads for FakePads {
        type Actuator = u32;

        fn has_vibration(&self) -> bool {
            !self.no_vibration
        }

        fn connected(&self) -> Vec<BrowserPad<u32>> {
            self.pads
                .iter()
                .map(|pad| BrowserPad {
                    index: pad.index,
                    timestamp: pad.timestamp,
                    actuator: pad.actuator.then_some(pad.index),
                    dual_rumble: pad.dual_rumble,
                })
                .collect()
        }

        fn play(&self, actuator: &u32, levels: MotorLevels, milliseconds: f64) {
            let call = Call::Play(*actuator, levels.low(), levels.high(), milliseconds);
            self.calls.borrow_mut().push(call);
        }

        fn reset(&self, actuator: &u32) {
            self.calls.borrow_mut().push(Call::Reset(*actuator));
        }
    }

    fn motors(pads: Vec<FakePad>) -> BrowserMotors<FakePads> {
        BrowserMotors::new(FakePads {
            pads,
            ..FakePads::default()
        })
    }

    fn start(low: f32, high: f32, seconds: f32) -> MotorCommand {
        MotorCommand::Start {
            levels: MotorLevels::unchecked(low, high),
            seconds,
        }
    }

    fn change(low: f32, high: f32, seconds: f32) -> MotorCommand {
        MotorCommand::Change {
            levels: MotorLevels::unchecked(low, high),
            seconds,
        }
    }

    fn calls(motors: &BrowserMotors<FakePads>) -> Vec<Call> {
        motors.pads.calls.borrow().clone()
    }

    #[test]
    fn the_status_checks_the_api_then_the_pad_then_the_motors_then_the_effect() {
        let no_vibration = BrowserMotors::new(FakePads {
            no_vibration: true,
            pads: vec![pad(0, 1.0)],
            ..FakePads::default()
        });
        let no_motors = motors(vec![FakePad {
            actuator: false,
            ..pad(0, 1.0)
        }]);
        let no_dual_rumble = motors(vec![FakePad {
            dual_rumble: false,
            ..pad(0, 1.0)
        }]);

        assert_eq!(no_vibration.status(), VibrationStatus::Unsupported);
        assert_eq!(motors(Vec::new()).status(), VibrationStatus::NoGamepad);
        assert_eq!(no_motors.status(), VibrationStatus::NoMotors);
        assert_eq!(no_dual_rumble.status(), VibrationStatus::Unsupported);
        assert_eq!(motors(vec![pad(0, 1.0)]).status(), VibrationStatus::Ready);
    }

    #[test]
    fn the_status_is_of_the_pad_with_the_newest_timestamp() {
        let older_without_motors = FakePad {
            actuator: false,
            ..pad(0, 1.0)
        };

        assert_eq!(
            motors(vec![older_without_motors, pad(1, 2.0)]).status(),
            VibrationStatus::Ready
        );
        assert_eq!(
            motors(vec![pad(1, 0.5), older_without_motors]).status(),
            VibrationStatus::NoMotors
        );
    }

    #[test]
    fn a_mix_stays_on_its_pad_and_a_new_mix_on_another_pad_resets_the_old_one_first() {
        let mut motors = motors(vec![pad(0, 1.0), pad(1, 0.5)]);
        motors.apply(start(0.5, 0.5, 2.0));
        motors.pads.pads[1].timestamp = 3.0;

        motors.apply(change(0.8, 0.2, 1.5));
        motors.apply(MotorCommand::Stop);
        motors.apply(start(0.4, 0.4, 0.1));
        motors.apply(start(0.6, 0.6, 0.1));
        motors.pads.pads[0].timestamp = 4.0;
        motors.apply(start(0.3, 0.3, 0.2));

        assert_eq!(
            calls(&motors),
            [
                Call::Play(0, 0.5, 0.5, 2000.0),
                Call::Play(0, 0.8, 0.2, 1500.0),
                Call::Reset(0),
                Call::Play(1, 0.4, 0.4, 100.0),
                Call::Play(1, 0.6, 0.6, 100.0),
                Call::Reset(1),
                Call::Play(0, 0.3, 0.3, 200.0),
            ]
        );
    }

    #[test]
    fn a_new_mix_on_a_pad_that_cannot_play_it_resets_the_old_mix() {
        let mut motors = motors(vec![pad(0, 1.0), pad(1, 0.5)]);
        motors.apply(start(0.5, 0.5, 2.0));
        motors.pads.pads[1] = FakePad {
            dual_rumble: false,
            ..pad(1, 3.0)
        };

        motors.apply(start(0.4, 0.4, 0.1));
        motors.apply(change(0.8, 0.2, 1.5));

        assert!(!motors.holds_mix());
        assert_eq!(
            calls(&motors),
            [Call::Play(0, 0.5, 0.5, 2000.0), Call::Reset(0)]
        );
    }

    #[test]
    fn the_mix_is_held_from_its_start_to_its_stop() {
        let mut motors = motors(vec![pad(0, 1.0)]);
        assert!(!motors.holds_mix());

        motors.apply(start(0.5, 0.5, 0.1));
        assert!(motors.holds_mix());

        motors.apply(MotorCommand::Stop);
        assert!(!motors.holds_mix());
        motors.apply(MotorCommand::Stop);
        assert_eq!(
            calls(&motors),
            [Call::Play(0, 0.5, 0.5, 100.0), Call::Reset(0)]
        );
    }

    #[test]
    fn the_pad_of_the_mix_is_lost_when_no_connected_pad_has_its_index() {
        let mut motors = motors(vec![pad(0, 1.0), pad(1, 0.5)]);
        motors.apply(start(0.5, 0.5, 2.0));
        assert!(!motors.take_lost());

        motors.pads.pads.remove(0);
        assert!(motors.take_lost());
        motors.apply(change(0.8, 0.2, 1.5));

        assert!(!motors.take_lost());
        assert!(!motors.holds_mix());
        assert_eq!(calls(&motors), [Call::Play(0, 0.5, 0.5, 2000.0)]);
    }
}
