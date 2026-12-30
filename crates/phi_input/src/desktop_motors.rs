use crate::active_pad::ActivePad;
use crate::gamepad_devices::GamepadDevices;
use crate::motor_command::MotorCommand;
use crate::pad_event::PadEvent;
use crate::vibration_status::VibrationStatus;

/// Plays the commands of `Vibration` on the gamepads of the computer.
#[derive(Default)]
pub(crate) struct DesktopMotors {
    active: ActivePad,
    /// The pad of the last mix. A mix stays on it until the mix ends.
    mix_pad: Option<usize>,
    /// The pad of the mix disconnected since the last sync.
    mix_pad_lost: bool,
}

impl DesktopMotors {
    /// The gamepad that the player used last.
    #[cfg(test)]
    pub(crate) fn active_pad(&self) -> Option<usize> {
        self.active.active()
    }

    /// Follows an event of a pad, in the order of the device backend.
    pub(crate) fn event(&mut self, event: PadEvent, devices: &mut dyn GamepadDevices) {
        self.active.event(event);
        if let PadEvent::Disconnected(pad) = event {
            if self.mix_pad == Some(pad) {
                self.mix_pad = None;
                self.mix_pad_lost = true;
                devices.stop();
            }
        }
    }

    pub(crate) fn apply(&mut self, command: MotorCommand, devices: &mut dyn GamepadDevices) {
        match command {
            MotorCommand::Start { levels, seconds } => {
                let Some(pad) = self.active.active() else {
                    return;
                };
                if self.mix_pad.is_some_and(|mix_pad| mix_pad != pad) {
                    devices.stop();
                }
                self.mix_pad = Some(pad);
                devices.play(pad, levels, seconds);
            }
            MotorCommand::Change { levels, seconds } => {
                if let Some(pad) = self.mix_pad {
                    devices.play(pad, levels, seconds);
                }
            }
            MotorCommand::Stop => {
                if self.mix_pad.take().is_some() {
                    devices.stop();
                }
            }
        }
    }

    /// True while the devices keep the effect of a mix, also after the mix ended at its time.
    /// gilrs can still play that effect until a `Stop` drops it.
    pub(crate) fn holds_mix(&self) -> bool {
        self.mix_pad.is_some()
    }

    /// True one time after the pad of the mix disconnected.
    pub(crate) fn take_lost(&mut self) -> bool {
        std::mem::take(&mut self.mix_pad_lost)
    }

    pub(crate) fn status(&self, devices: Option<&dyn GamepadDevices>) -> VibrationStatus {
        // gilrs has no force feedback on macOS.
        if cfg!(target_os = "macos") {
            return VibrationStatus::Unsupported;
        }
        match (devices, self.active.active()) {
            (Some(devices), Some(pad)) if devices.has_motors(pad) => VibrationStatus::Ready,
            (Some(_), Some(_)) => VibrationStatus::NoMotors,
            _ => VibrationStatus::NoGamepad,
        }
    }
}
