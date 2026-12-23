use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::devices::{GamepadAxis, GamepadButton};
use crate::gamepad_devices::GamepadDevices;
use crate::motor_levels::MotorLevels;
use crate::pad_event::PadEvent;

/// What the fake gamepads got and what they give, shared with the test.
#[derive(Debug, Default)]
pub(crate) struct FakePads {
    pub(crate) events: VecDeque<PadEvent>,
    pub(crate) calls: Vec<Call>,
    pub(crate) no_motors: HashSet<usize>,
    /// The buttons that are down. A press of any pad holds South, and a release lets it go.
    buttons: HashSet<GamepadButton>,
}

/// A call to the motors of the fake gamepads.
#[derive(Debug, PartialEq)]
pub(crate) enum Call {
    Play(usize, MotorLevels, f32),
    Stop,
}

/// Gamepads for a test. They move no real motor.
pub(crate) struct FakeDevices(pub(crate) Rc<RefCell<FakePads>>);

impl GamepadDevices for FakeDevices {
    fn next_event(&mut self) -> Option<PadEvent> {
        let mut pads = self.0.borrow_mut();
        let event = pads.events.pop_front()?;
        match event {
            PadEvent::Pressed(_) => {
                pads.buttons.insert(GamepadButton::South);
            }
            PadEvent::Released(_) => {
                pads.buttons.remove(&GamepadButton::South);
            }
            _ => {}
        }
        Some(event)
    }

    fn state(&self) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>) {
        (self.0.borrow().buttons.clone(), HashMap::new())
    }

    fn has_motors(&self, pad: usize) -> bool {
        !self.0.borrow().no_motors.contains(&pad)
    }

    fn play(&mut self, pad: usize, levels: MotorLevels, seconds: f32) {
        self.0
            .borrow_mut()
            .calls
            .push(Call::Play(pad, levels, seconds));
    }

    fn stop(&mut self) {
        self.0.borrow_mut().calls.push(Call::Stop);
    }
}
