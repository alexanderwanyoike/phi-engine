use crate::gamepad_devices::GamepadDevices;
use crate::gilrs_devices::GilrsDevices;
use crate::pad_event::PadEvent;
use crate::state::InputState;

/// The resource that reads the gamepads of the computer in each frame. An app without it reads
/// no gamepad, so a test can give the gamepad state itself.
pub struct GamepadBackend {
    devices: Option<Box<dyn GamepadDevices>>,
}

impl GamepadBackend {
    pub(crate) fn new() -> Self {
        Self {
            devices: GilrsDevices::new()
                .map(|devices| Box::new(devices) as Box<dyn GamepadDevices>),
        }
    }

    pub(crate) fn poll(&mut self, input: &mut InputState) {
        let Some(devices) = self.devices.as_mut() else {
            return;
        };
        // The devices change the state of a gamepad when they give the event, so the state
        // after each button event keeps a tap that starts and ends before this frame.
        while let Some(event) = devices.next_event() {
            if matches!(event, PadEvent::Pressed(_) | PadEvent::Released(_)) {
                let (buttons, axes) = devices.state();
                input.set_waiting_gamepad_state(buttons, axes);
            }
        }

        let (buttons, axes) = devices.state();
        input.set_gamepad_state(buttons, axes);
    }
}
