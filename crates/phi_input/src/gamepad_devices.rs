use std::collections::{HashMap, HashSet};

use crate::devices::{GamepadAxis, GamepadButton};
use crate::pad_event::PadEvent;

/// The gamepads of the computer. A test gives a fake, so that it reads no real pad.
pub(crate) trait GamepadDevices {
    /// The next event of a pad, in the order of the device backend. After it, `state` gives the
    /// state that includes this event.
    fn next_event(&mut self) -> Option<PadEvent>;

    /// The buttons that are down and the axes of all connected gamepads.
    fn state(&self) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>);
}
