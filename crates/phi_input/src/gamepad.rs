use crate::active_pad::ActivePad;
use crate::gamepad_devices::GamepadDevices;
use crate::gilrs_devices::GilrsDevices;
use crate::pad_event::PadEvent;
use crate::state::InputState;

/// The resource that reads the gamepads of the computer in each frame. An app without it reads
/// no gamepad, so a test can give the gamepad state itself.
pub struct GamepadBackend {
    devices: Option<Box<dyn GamepadDevices>>,
    active: ActivePad,
}

impl GamepadBackend {
    pub(crate) fn new() -> Self {
        Self::of(GilrsDevices::new().map(|devices| Box::new(devices) as Box<dyn GamepadDevices>))
    }

    #[cfg(test)]
    pub(crate) fn with_devices(devices: impl GamepadDevices + 'static) -> Self {
        Self::of(Some(Box::new(devices)))
    }

    fn of(devices: Option<Box<dyn GamepadDevices>>) -> Self {
        Self {
            devices,
            active: ActivePad::default(),
        }
    }

    /// The gamepad that the player used last.
    pub(crate) fn active_pad(&self) -> Option<usize> {
        self.active.active()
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
            self.active.event(event);
        }

        let (buttons, axes) = devices.state();
        input.set_gamepad_state(buttons, axes);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::GamepadBackend;
    use crate::fake_devices::{FakeDevices, FakePads};
    use crate::pad_event::PadEvent;
    use crate::state::InputState;

    const A: usize = 0;
    const B: usize = 1;

    fn backend() -> (GamepadBackend, Rc<RefCell<FakePads>>) {
        let pads = Rc::new(RefCell::new(FakePads::default()));
        let backend = GamepadBackend::with_devices(FakeDevices(Rc::clone(&pads)));
        (backend, pads)
    }

    fn poll(backend: &mut GamepadBackend, pads: &RefCell<FakePads>, events: &[PadEvent]) {
        pads.borrow_mut().events.extend(events.iter().copied());
        backend.poll(&mut InputState::default());
    }

    #[test]
    fn the_events_of_one_frame_count_in_their_order() {
        let (mut backend, pads) = backend();
        poll(
            &mut backend,
            &pads,
            &[PadEvent::Connected(A), PadEvent::Connected(B)],
        );

        poll(
            &mut backend,
            &pads,
            &[PadEvent::Pressed(B), PadEvent::Disconnected(B)],
        );
        assert_eq!(backend.active_pad(), Some(A));

        poll(
            &mut backend,
            &pads,
            &[PadEvent::Connected(B), PadEvent::Pressed(B)],
        );
        assert_eq!(backend.active_pad(), Some(B));
    }
}
