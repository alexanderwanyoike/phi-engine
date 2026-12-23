use std::collections::HashMap;

use crate::devices::GamepadAxis;
use crate::pad_event::PadEvent;
use crate::state::STICK_PRESS;

/// The gamepad that the player used last. A pulse plays on it.
#[derive(Debug, Default)]
pub(crate) struct ActivePad {
    /// The connected pads, in the order of their connection.
    connected: Vec<usize>,
    /// A pad that the player used, while it stays connected.
    used: Option<usize>,
    axes: HashMap<(usize, GamepadAxis), f32>,
}

impl ActivePad {
    pub(crate) fn event(&mut self, event: PadEvent) {
        match event {
            PadEvent::Connected(pad) => {
                if !self.connected.contains(&pad) {
                    self.connected.push(pad);
                }
            }
            PadEvent::Disconnected(pad) => {
                self.connected.retain(|&connected| connected != pad);
                self.axes.retain(|&(axis_pad, _), _| axis_pad != pad);
                if self.used == Some(pad) {
                    self.used = None;
                }
            }
            PadEvent::Pressed(pad) => self.used = Some(pad),
            PadEvent::Released(_) => {}
            PadEvent::Axis { pad, axis, value } => {
                let before = self.axes.insert((pad, axis), value).unwrap_or(0.0);
                // The same rule as `Input.lastDevice`, so a held stick does not count again.
                if value.abs() >= STICK_PRESS && before.abs() < STICK_PRESS {
                    self.used = Some(pad);
                }
            }
        }
    }

    /// The pad that the player used last, or else the first connected pad.
    pub(crate) fn active(&self) -> Option<usize> {
        self.used.or_else(|| self.connected.first().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::ActivePad;
    use crate::devices::GamepadAxis;
    use crate::pad_event::PadEvent;

    const A: usize = 0;
    const B: usize = 1;

    fn pads(events: &[PadEvent]) -> ActivePad {
        let mut pads = ActivePad::default();
        for event in events {
            pads.event(*event);
        }
        pads
    }

    fn stick(pad: usize, value: f32) -> PadEvent {
        PadEvent::Axis {
            pad,
            axis: GamepadAxis::LeftStickX,
            value,
        }
    }

    #[test]
    fn a_press_makes_a_pad_active_and_a_held_stick_does_not_take_it_back() {
        let pads = pads(&[
            PadEvent::Connected(A),
            PadEvent::Connected(B),
            stick(A, 0.9),
            PadEvent::Pressed(B),
            stick(A, 0.95),
            stick(A, 0.8),
        ]);

        assert_eq!(pads.active(), Some(B));
    }
}
