use crate::active_pad::ActivePad;
use crate::gamepad_devices::GamepadDevices;
use crate::gilrs_devices::GilrsDevices;
use crate::motor_command::MotorCommand;
use crate::pad_event::PadEvent;
use crate::state::InputState;

/// The resource that reads the gamepads of the computer in each frame. An app without it reads
/// no gamepad, so a test can give the gamepad state itself.
pub struct GamepadBackend {
    devices: Option<Box<dyn GamepadDevices>>,
    active: ActivePad,
    /// The pad of the last mix. A mix stays on it until the mix ends.
    mix_pad: Option<usize>,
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
            mix_pad: None,
        }
    }

    /// The gamepad that the player used last.
    pub(crate) fn active_pad(&self) -> Option<usize> {
        self.active.active()
    }

    /// Plays a command of `Vibration` on the gamepads.
    pub fn apply(&mut self, command: MotorCommand) {
        let Some(devices) = self.devices.as_mut() else {
            return;
        };
        match command {
            MotorCommand::Start { levels, seconds } => {
                let Some(pad) = self.active.active() else {
                    return;
                };
                if self.mix_pad.is_some_and(|mix_pad| mix_pad != pad) {
                    devices.stop();
                }
                self.mix_pad = Some(pad);
                devices.play(pad, levels, seconds);
            }
            MotorCommand::Change { levels, seconds } => {
                if let Some(pad) = self.mix_pad {
                    devices.play(pad, levels, seconds);
                }
            }
            MotorCommand::Stop => {
                if self.mix_pad.take().is_some() {
                    devices.stop();
                }
            }
        }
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
    use crate::fake_devices::{Call, FakeDevices, FakePads};
    use crate::motor_command::MotorCommand;
    use crate::motor_levels::MotorLevels;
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

    fn levels(low: f32, high: f32) -> MotorLevels {
        MotorLevels::new(low, high).unwrap()
    }

    fn start(low: f32, high: f32, seconds: f32) -> MotorCommand {
        MotorCommand::Start {
            levels: levels(low, high),
            seconds,
        }
    }

    fn change(low: f32, high: f32, seconds: f32) -> MotorCommand {
        MotorCommand::Change {
            levels: levels(low, high),
            seconds,
        }
    }

    /// A backend with the pads A and B, where the player used `active` last.
    fn two_pads(active: usize) -> (GamepadBackend, Rc<RefCell<FakePads>>) {
        let (mut backend, pads) = backend();
        poll(
            &mut backend,
            &pads,
            &[
                PadEvent::Connected(A),
                PadEvent::Connected(B),
                PadEvent::Pressed(active),
            ],
        );
        (backend, pads)
    }

    #[test]
    fn a_start_plays_on_the_active_pad() {
        let (mut backend, pads) = two_pads(B);

        backend.apply(start(0.8, 0.2, 0.3));

        assert_eq!(pads.borrow().calls, [Call::Play(B, levels(0.8, 0.2), 0.3)]);
    }

    #[test]
    fn a_mix_stays_on_its_pad_when_another_pad_becomes_active() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(start(0.5, 0.5, 1.0));

        poll(&mut backend, &pads, &[PadEvent::Pressed(B)]);
        backend.apply(change(0.9, 0.5, 0.8));

        assert_eq!(
            pads.borrow().calls,
            [
                Call::Play(A, levels(0.5, 0.5), 1.0),
                Call::Play(A, levels(0.9, 0.5), 0.8),
            ]
        );
    }

    #[test]
    fn a_start_on_another_pad_stops_the_pad_of_the_last_mix_first() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(start(0.5, 0.5, 1.0));
        poll(&mut backend, &pads, &[PadEvent::Pressed(B)]);

        // The last mix ended in the same update as the new pulse started.
        backend.apply(start(0.3, 0.3, 0.2));

        assert_eq!(
            pads.borrow().calls,
            [
                Call::Play(A, levels(0.5, 0.5), 1.0),
                Call::Stop,
                Call::Play(B, levels(0.3, 0.3), 0.2),
            ]
        );
    }

    #[test]
    fn a_change_in_each_frame_replaces_the_effect_on_the_same_pad_with_no_stop() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(start(0.1, 0.1, 2.0));
        let mut level = 0.1;
        for _ in 0..30 {
            level += 0.02;
            backend.apply(change(level, level, 2.0));
        }

        let calls = &pads.borrow().calls;
        assert_eq!(calls.len(), 31);
        assert!(calls
            .iter()
            .all(|call| matches!(call, Call::Play(A, _, seconds) if *seconds == 2.0)));
    }

    #[test]
    fn a_stop_stops_the_pad_of_the_mix() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(start(0.5, 0.5, 1.0));

        backend.apply(MotorCommand::Stop);

        assert_eq!(
            pads.borrow().calls,
            [Call::Play(A, levels(0.5, 0.5), 1.0), Call::Stop]
        );
    }

    #[test]
    fn a_start_with_no_pad_plays_nothing() {
        let (mut backend, pads) = backend();

        backend.apply(start(0.5, 0.5, 1.0));

        assert_eq!(pads.borrow().calls, []);
    }
}
