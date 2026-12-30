use crate::devices::GamepadAxis;

/// An event of one gamepad, with the number that the gamepad backend gives the pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PadEvent {
    Connected(usize),
    Disconnected(usize),
    Pressed(usize),
    Released(usize),
    Axis {
        pad: usize,
        axis: GamepadAxis,
        value: f32,
    },
}
