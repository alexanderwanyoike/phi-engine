use std::collections::{HashMap, HashSet, VecDeque};

use crate::devices::{GamepadAxis, GamepadButton};
use crate::gamepad_devices::GamepadDevices;
#[cfg(not(target_arch = "wasm32"))]
use crate::motor_levels::MotorLevels;
use crate::pad_event::PadEvent;
#[cfg(not(target_arch = "wasm32"))]
use crate::rumble_effect::RumbleEffect;

/// The gamepads of the computer, through gilrs.
pub(crate) struct GilrsDevices {
    gilrs: gilrs::Gilrs,
    /// The pads that were connected before the first event.
    connected_at_start: VecDeque<PadEvent>,
    /// gilrs stops an effect when its last handle drops.
    #[cfg(not(target_arch = "wasm32"))]
    effect: Option<gilrs::ff::Effect>,
}

impl GilrsDevices {
    pub(crate) fn new() -> Option<Self> {
        match gilrs::Gilrs::new() {
            Ok(gilrs) => {
                tracing::info!("Gamepad backend (gilrs) initialized");
                let connected_at_start = gilrs
                    .gamepads()
                    .map(|(id, _)| PadEvent::Connected(usize::from(id)))
                    .collect();
                Some(Self {
                    gilrs,
                    connected_at_start,
                    #[cfg(not(target_arch = "wasm32"))]
                    effect: None,
                })
            }
            Err(err) => {
                tracing::debug!(%err, "No gamepad backend available; keyboard/mouse/synthetic active");
                None
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn gamepad(&self, pad: usize) -> Option<gilrs::Gamepad<'_>> {
        self.gilrs
            .gamepads()
            .map(|(_, gamepad)| gamepad)
            .find(|gamepad| usize::from(gamepad.id()) == pad)
    }
}

impl GamepadDevices for GilrsDevices {
    fn next_event(&mut self) -> Option<PadEvent> {
        if let Some(event) = self.connected_at_start.pop_front() {
            return Some(event);
        }
        while let Some(event) = self.gilrs.next_event() {
            let pad = usize::from(event.id);
            let event = match event.event {
                gilrs::EventType::ButtonPressed(..) => Some(PadEvent::Pressed(pad)),
                gilrs::EventType::ButtonReleased(..) => Some(PadEvent::Released(pad)),
                gilrs::EventType::AxisChanged(axis, value, _) => {
                    stick_axis(axis).map(|axis| PadEvent::Axis { pad, axis, value })
                }
                gilrs::EventType::Connected => Some(PadEvent::Connected(pad)),
                gilrs::EventType::Disconnected => Some(PadEvent::Disconnected(pad)),
                _ => None,
            };
            if event.is_some() {
                return event;
            }
        }
        None
    }

    fn state(&self) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>) {
        read_state(&self.gilrs)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn has_motors(&self, pad: usize) -> bool {
        self.gamepad(pad)
            .is_some_and(|gamepad| gamepad.is_ff_supported())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn play(&mut self, pad: usize, levels: MotorLevels, seconds: f32) {
        let Some(id) = self.gamepad(pad).map(|gamepad| gamepad.id()) else {
            self.effect = None;
            return;
        };
        let rumble = RumbleEffect::new(levels, seconds);
        let mut builder = gilrs::ff::EffectBuilder::new();
        for part in rumble.parts {
            builder.add_effect(part);
        }
        let effect = builder
            .repeat(rumble.repeat)
            .gamepads(&[id])
            .finish(&mut self.gilrs)
            .and_then(|effect| effect.play().map(|()| effect));
        match effect {
            // The old effect drops after the new one plays. The gilrs thread reads both in this
            // order, so the pad has no tick with no level. If the thread reads them in two
            // ticks, one tick plays the sum of both, which is better than a gap.
            Ok(effect) => self.effect = Some(effect),
            Err(err) => {
                tracing::debug!(%err, "The gamepad does not vibrate");
                self.effect = None;
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn stop(&mut self) {
        self.effect = None;
    }
}

const STICK_AXES: [(gilrs::Axis, GamepadAxis); 4] = [
    (gilrs::Axis::LeftStickX, GamepadAxis::LeftStickX),
    (gilrs::Axis::LeftStickY, GamepadAxis::LeftStickY),
    (gilrs::Axis::RightStickX, GamepadAxis::RightStickX),
    (gilrs::Axis::RightStickY, GamepadAxis::RightStickY),
];

fn stick_axis(axis: gilrs::Axis) -> Option<GamepadAxis> {
    STICK_AXES
        .iter()
        .find_map(|&(src, dst)| (src == axis).then_some(dst))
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
        for (src, dst) in STICK_AXES {
            let v = gp.value(src);
            if v.abs() > 0.01 {
                axes.insert(dst, v);
            }
        }
    }
    (buttons, axes)
}
