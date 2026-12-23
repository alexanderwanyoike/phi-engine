use crate::active_pad::ActivePad;
use crate::gamepad_devices::GamepadDevices;
use crate::gilrs_devices::GilrsDevices;
use crate::motor_command::MotorCommand;
use crate::pad_event::PadEvent;
use crate::state::InputState;
use crate::vibration::Vibration;
use crate::vibration_status::VibrationStatus;

/// The resource that reads the gamepads of the computer in each frame. An app without it reads
/// no gamepad, so a test can give the gamepad state itself.
pub struct GamepadBackend {
    devices: Option<Box<dyn GamepadDevices>>,
    active: ActivePad,
    /// The pad of the last mix. A mix stays on it until the mix ends.
    mix_pad: Option<usize>,
    /// The pad of the mix disconnected since the last sync.
    mix_pad_lost: bool,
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
            mix_pad_lost: false,
        }
    }

    /// The gamepad that the player used last.
    #[cfg(test)]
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

    /// True while the backend keeps the effect of a mix, also after the mix ended at its time.
    /// gilrs can still play that effect until a `Stop` drops it.
    pub fn holds_mix(&self) -> bool {
        self.mix_pad.is_some()
    }

    /// Gives the status of the active pad and a lost pad of the mix to a window host.
    pub(crate) fn sync_vibration(&mut self, vibration: &mut Vibration) {
        if std::mem::take(&mut self.mix_pad_lost) {
            vibration.pad_lost();
        }
        if vibration.uses_window_host() {
            vibration.set_pad(self.status());
        }
    }

    fn status(&self) -> VibrationStatus {
        // gilrs has no force feedback on macOS.
        if cfg!(target_os = "macos") {
            return VibrationStatus::Unsupported;
        }
        match (self.devices.as_ref(), self.active.active()) {
            (Some(devices), Some(pad)) if devices.has_motors(pad) => VibrationStatus::Ready,
            (Some(_), Some(_)) => VibrationStatus::NoMotors,
            _ => VibrationStatus::NoGamepad,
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
            if let PadEvent::Disconnected(pad) = event {
                if self.mix_pad == Some(pad) {
                    self.mix_pad = None;
                    self.mix_pad_lost = true;
                    devices.stop();
                }
            }
        }

        let (buttons, axes) = devices.state();
        input.set_gamepad_state(buttons, axes);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    use super::GamepadBackend;
    use crate::action_map::{InputBinding, InputMap};
    use crate::devices::GamepadButton;
    use crate::fake_devices::{Call, FakeDevices, FakePads};
    use crate::motor_command::MotorCommand;
    use crate::motor_levels::MotorLevels;
    use crate::pad_event::PadEvent;
    use crate::pulse::Pulse;
    use crate::pulse_gate::PulseGate;
    use crate::state::InputState;
    use crate::vibration::Vibration;
    use crate::vibration_status::VibrationStatus;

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

    fn window_vibration() -> Vibration {
        let mut vibration = Vibration::default();
        vibration.use_window_host();
        vibration
    }

    /// macOS has no motor output in gilrs.
    fn on_this_system(status: VibrationStatus) -> VibrationStatus {
        if cfg!(target_os = "macos") {
            VibrationStatus::Unsupported
        } else {
            status
        }
    }

    #[test]
    fn a_window_host_gets_the_status_of_the_active_pad() {
        let (mut backend, pads) = two_pads(B);
        pads.borrow_mut().no_motors.insert(A);
        let mut vibration = window_vibration();

        backend.sync_vibration(&mut vibration);
        assert_eq!(vibration.status(), on_this_system(VibrationStatus::Ready));

        poll(&mut backend, &pads, &[PadEvent::Pressed(A)]);
        backend.sync_vibration(&mut vibration);
        assert_eq!(
            vibration.status(),
            on_this_system(VibrationStatus::NoMotors)
        );

        poll(
            &mut backend,
            &pads,
            &[PadEvent::Disconnected(A), PadEvent::Disconnected(B)],
        );
        backend.sync_vibration(&mut vibration);
        assert_eq!(
            vibration.status(),
            on_this_system(VibrationStatus::NoGamepad)
        );
    }

    #[test]
    fn a_real_pad_does_not_change_the_status_with_no_window_host() {
        let (mut backend, _pads) = two_pads(B);
        let mut vibration = Vibration::default();
        vibration.set_pad(VibrationStatus::NoMotors);

        backend.sync_vibration(&mut vibration);

        assert_eq!(vibration.status(), VibrationStatus::NoMotors);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_disconnect_of_the_pad_of_the_mix_ends_the_pulses_with_no_error() {
        let frame = Duration::from_millis(16);
        let (mut backend, pads) = two_pads(A);
        let mut vibration = window_vibration();
        backend.sync_vibration(&mut vibration);
        let mut world = phi_core::World::new();
        world.insert_resource(vibration);
        crate::vibration::vibrate(&mut world, Pulse::new(levels(0.5, 0.5), 1.0).unwrap());
        let vibration = world.get_resource_mut::<Vibration>().unwrap();
        backend.apply(vibration.advance(frame, PulseGate::Open).unwrap());

        poll(&mut backend, &pads, &[PadEvent::Disconnected(A)]);
        backend.sync_vibration(vibration);

        assert_eq!(vibration.motors(), MotorLevels::ZERO);
        assert_eq!(vibration.advance(frame, PulseGate::Open), None);
        assert_eq!(
            pads.borrow().calls,
            [Call::Play(A, levels(0.5, 0.5), 1.0), Call::Stop]
        );
        assert_eq!(backend.active_pad(), Some(B));
    }

    #[test]
    fn a_stop_with_no_mix_and_a_change_after_a_lost_pad_play_nothing() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(MotorCommand::Stop);
        backend.apply(start(0.5, 0.5, 1.0));

        poll(
            &mut backend,
            &pads,
            &[PadEvent::Disconnected(A), PadEvent::Connected(A)],
        );
        backend.apply(change(0.9, 0.9, 0.8));

        assert_eq!(
            pads.borrow().calls,
            [Call::Play(A, levels(0.5, 0.5), 1.0), Call::Stop]
        );
    }

    #[test]
    fn a_start_on_the_same_pad_after_a_mix_that_ended_by_itself_stops_nothing() {
        let (mut backend, pads) = two_pads(A);
        backend.apply(start(0.5, 0.5, 0.1));

        backend.apply(start(0.3, 0.3, 0.2));

        assert_eq!(
            pads.borrow().calls,
            [
                Call::Play(A, levels(0.5, 0.5), 0.1),
                Call::Play(A, levels(0.3, 0.3), 0.2),
            ]
        );
    }

    #[test]
    fn a_window_host_with_no_gamepad_backend_gets_no_gamepad() {
        let mut backend = GamepadBackend::of(None);
        let mut vibration = window_vibration();
        vibration.set_pad(VibrationStatus::Ready);

        backend.sync_vibration(&mut vibration);

        assert_eq!(
            vibration.status(),
            on_this_system(VibrationStatus::NoGamepad)
        );
    }

    #[test]
    fn a_tap_that_starts_and_ends_in_one_frame_presses_the_action_one_time() {
        let (mut backend, pads) = backend();
        let mut map = InputMap::default();
        map.bind_action("jump", vec![InputBinding::Gamepad(GamepadButton::South)]);
        let mut input = InputState::with_map(map);
        pads.borrow_mut().events.extend([
            PadEvent::Connected(A),
            PadEvent::Pressed(A),
            PadEvent::Released(A),
        ]);

        let mut presses = 0;
        for _ in 0..3 {
            backend.poll(&mut input);
            input.evaluate_frame();
            if input.is_action_just_pressed("jump") {
                presses += 1;
            }
            input.end_frame();
        }

        assert_eq!(presses, 1);
    }

    #[test]
    fn the_backend_holds_a_mix_from_its_start_to_its_stop_also_after_its_time() {
        let (mut backend, _pads) = two_pads(A);
        assert!(!backend.holds_mix());

        backend.apply(start(0.5, 0.5, 0.1));
        assert!(backend.holds_mix());

        backend.apply(MotorCommand::Stop);
        assert!(!backend.holds_mix());
    }
}
