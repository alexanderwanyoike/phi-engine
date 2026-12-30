use std::collections::{HashMap, HashSet};

use crate::devices::{GamepadAxis, GamepadButton};
#[cfg(not(target_arch = "wasm32"))]
use crate::motor_levels::MotorLevels;
use crate::pad_event::PadEvent;

/// The gamepads of the computer. A test gives a fake, so that it reads no real pad.
pub(crate) trait GamepadDevices {
    /// The next event of a pad, in the order of the device backend. After it, `state` gives the
    /// state that includes this event.
    fn next_event(&mut self) -> Option<PadEvent>;

    /// The buttons that are down and the axes of all connected gamepads.
    fn state(&self) -> (HashSet<GamepadButton>, HashMap<GamepadAxis, f32>);

    /// True when `pad` is connected and has motors. gilrs has no vibration on a page.
    #[cfg(not(target_arch = "wasm32"))]
    fn has_motors(&self, pad: usize) -> bool;

    /// Plays these levels on `pad` for this time. They replace the levels that play now.
    #[cfg(not(target_arch = "wasm32"))]
    fn play(&mut self, pad: usize, levels: MotorLevels, seconds: f32);

    /// Stops the levels that play now.
    #[cfg(not(target_arch = "wasm32"))]
    fn stop(&mut self);
}
