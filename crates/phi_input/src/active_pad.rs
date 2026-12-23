use crate::pad_event::PadEvent;

/// The gamepad that the player used last. A pulse plays on it.
#[derive(Debug, Default)]
pub(crate) struct ActivePad {}

impl ActivePad {
    pub(crate) fn event(&mut self, _event: PadEvent) {}

    pub(crate) fn active(&self) -> Option<usize> {
        None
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
