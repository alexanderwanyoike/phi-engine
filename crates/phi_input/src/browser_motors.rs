use crate::motor_command::MotorCommand;
use crate::motor_levels::MotorLevels;
use crate::vibration_status::VibrationStatus;

/// A connected gamepad of a page, as `navigator.getGamepads()` gives it.
pub(crate) struct BrowserPad<A> {
    pub(crate) timestamp: f64,
    /// `vibrationActuator`, which is `null` for a pad with no motors.
    pub(crate) actuator: Option<A>,
}

/// The Gamepad API of a page. A test gives a fake, so that it reads no real pad.
pub(crate) trait BrowserPads {
    type Actuator;

    fn connected(&self) -> Vec<BrowserPad<Self::Actuator>>;

    /// Plays `dual-rumble` with these levels for this time. It replaces the effect that plays.
    fn play(&self, actuator: &Self::Actuator, levels: MotorLevels, milliseconds: f64);
}

/// Plays the commands of `Vibration` on the gamepads of a page.
pub(crate) struct BrowserMotors<P: BrowserPads> {
    pads: P,
}

impl<P: BrowserPads> BrowserMotors<P> {
    pub(crate) fn new(pads: P) -> Self {
        Self { pads }
    }

    pub(crate) fn status(&self) -> VibrationStatus {
        match self.newest() {
            Some(BrowserPad {
                actuator: Some(_), ..
            }) => VibrationStatus::Ready,
            _ => VibrationStatus::NoGamepad,
        }
    }

    pub(crate) fn apply(&mut self, command: MotorCommand) {
        if let MotorCommand::Start { levels, seconds } = command {
            if let Some(actuator) = self.newest().and_then(|pad| pad.actuator) {
                self.pads.play(&actuator, levels, milliseconds(seconds));
            }
        }
    }

    pub(crate) fn holds_mix(&self) -> bool {
        false
    }

    pub(crate) fn take_lost(&mut self) -> bool {
        false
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
