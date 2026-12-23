use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::devices::{GamepadAxis, GamepadButton};
use crate::gamepad_devices::GamepadDevices;
use crate::pad_event::PadEvent;

/// What the fake gamepads got and what they give, shared with the test.
#[derive(Debug, Default)]
pub(crate) struct FakePads {
    pub(crate) events: VecDeque<PadEvent>,
}

/// Gamepads for a test. They move no real motor.
pub(crate) struct FakeDevices(pub(crate) Rc<RefCell<FakePads>>);

impl GamepadDevices for FakeDevices {
    fn next_event(&mut self) -> Option<PadEvent> {
        self.0.borrow_mut().events.pop_front()
    }

    fn state(&self) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>) {
        (HashSet::new(), HashMap::new())
    }
}
