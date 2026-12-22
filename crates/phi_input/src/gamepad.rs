use std::collections::{HashMap, HashSet};

use crate::devices::{GamepadAxis, GamepadButton};
use crate::state::InputState;

/// The resource that reads the gamepads of the computer with gilrs in each frame. An app
/// without it reads no gamepad, so a test can give the gamepad state itself.
pub struct GamepadBackend {
    gilrs: Option<gilrs::Gilrs>,
}

impl GamepadBackend {
    pub(crate) fn new() -> Self {
        match gilrs::Gilrs::new() {
            Ok(g) => {
                tracing::info!("Gamepad backend (gilrs) initialized");
                Self { gilrs: Some(g) }
            }
            Err(err) => {
                tracing::debug!(%err, "No gamepad backend available; keyboard/mouse/synthetic active");
                Self { gilrs: None }
            }
        }
    }

    pub(crate) fn poll(&mut self, input: &mut InputState) {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return;
        };
        // gilrs changes the state of a gamepad when it gives the event, so the state after
        // each button event keeps a tap that starts and ends before this frame.
        while let Some(event) = gilrs.next_event() {
            if matches!(
                event.event,
                gilrs::EventType::ButtonPressed(..) | gilrs::EventType::ButtonReleased(..)
            ) {
                let (buttons, axes) = read_state(gilrs);
                input.set_waiting_gamepad_state(buttons, axes);
            }
        }

        let (buttons, axes) = read_state(gilrs);
        input.set_gamepad_state(buttons, axes);
    }
}

/// The buttons that are down and the axes of all connected gamepads.
fn read_state(gilrs: &gilrs::Gilrs) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>) {
    let mut buttons = HashSet::new();
    let mut axes = HashMap::new();

    for (_id, gp) in gilrs.gamepads() {
        if !gp.is_connected() {
            continue;
        }
        let button_pairs = [
            (gilrs::Button::South, GamepadButton::South),
            (gilrs::Button::East, GamepadButton::East),
            (gilrs::Button::West, GamepadButton::West),
            (gilrs::Button::North, GamepadButton::North),
            (gilrs::Button::LeftTrigger, GamepadButton::LeftBumper),
            (gilrs::Button::RightTrigger, GamepadButton::RightBumper),
            (gilrs::Button::LeftTrigger2, GamepadButton::LeftTrigger),
            (gilrs::Button::RightTrigger2, GamepadButton::RightTrigger),
            (gilrs::Button::Start, GamepadButton::Start),
            (gilrs::Button::Select, GamepadButton::Select),
            (gilrs::Button::DPadUp, GamepadButton::DPadUp),
            (gilrs::Button::DPadDown, GamepadButton::DPadDown),
            (gilrs::Button::DPadLeft, GamepadButton::DPadLeft),
            (gilrs::Button::DPadRight, GamepadButton::DPadRight),
        ];
        for (src, dst) in button_pairs {
            if gp.is_pressed(src) {
                buttons.insert(dst);
            }
        }
        let axis_pairs = [
            (gilrs::Axis::LeftStickX, GamepadAxis::LeftStickX),
            (gilrs::Axis::LeftStickY, GamepadAxis::LeftStickY),
            (gilrs::Axis::RightStickX, GamepadAxis::RightStickX),
            (gilrs::Axis::RightStickY, GamepadAxis::RightStickY),
        ];
        for (src, dst) in axis_pairs {
            let v = gp.value(src);
            if v.abs() > 0.01 {
                axes.insert(dst, v);
            }
        }
    }
    (buttons, axes)
}
