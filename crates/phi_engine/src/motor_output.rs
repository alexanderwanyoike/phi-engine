use std::marker::PhantomData;
use std::time::Duration;

use phi_core::World;
use phi_input::{GamepadBackend, MotorCommand};
use web_time::Instant;

use crate::vibration_clock::VibrationClock;

/// A stop drops the gilrs effect. The gilrs thread reads the drop at its next tick, at most 50 ms
/// later, and writes 0 to the pad in that tick. One more tick is a margin for a late thread. If
/// the process ends before that write, a motor can stay on, on Windows.
pub(crate) const GILRS_STOP_WAIT: Duration = Duration::from_millis(100);

/// The gamepads of a window host. A test gives a fake, so that no test moves a real motor.
pub(crate) trait Motors: 'static {
    fn holds_mix(&self) -> bool;
    fn apply(&mut self, command: MotorCommand);
}

impl Motors for GamepadBackend {
    fn holds_mix(&self) -> bool {
        GamepadBackend::holds_mix(self)
    }

    fn apply(&mut self, command: MotorCommand) {
        GamepadBackend::apply(self, command);
    }
}

/// Plays the pulses of a window host on the gamepads, and stops them when the game ends.
pub(crate) struct MotorOutput<M: Motors = GamepadBackend> {
    clock: VibrationClock,
    /// The time of the last stop that dropped an effect. gilrs counts the time of an effect in
    /// its own ticks, so only a stop tells when the effect ends.
    stopped: Option<Instant>,
    motors: PhantomData<fn() -> M>,
}

impl<M: Motors> MotorOutput<M> {
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            clock: VibrationClock::new(now),
            stopped: None,
            motors: PhantomData,
        }
    }

    /// Moves the pulses on, and sends the command to the gamepads.
    pub(crate) fn play(&mut self, now: Instant, world: &mut World, has_window_focus: bool) {
        if let Some(command) = self.clock.advance(now, world, has_window_focus) {
            self.send(world, command, now);
        }
    }

    fn send(&mut self, world: &mut World, command: MotorCommand, now: Instant) {
        let Some(motors) = world.get_resource_mut::<M>() else {
            return;
        };
        if command == MotorCommand::Stop && motors.holds_mix() {
            self.stopped = Some(now);
        }
        motors.apply(command);
    }

    /// Stops the motors, finishes the last saves, and then waits for the rest of
    /// `GILRS_STOP_WAIT` after the last stop that dropped an effect.
    pub(crate) fn leave(
        &mut self,
        world: &mut World,
        mut now: impl FnMut() -> Instant,
        finish_saves: impl FnOnce(&mut World),
        sleep: impl FnOnce(Duration),
    ) {
        let at = now();
        // The closed gate ends the pulses, and `play` sends the stop.
        self.play(at, world, false);
        // A mix that ended at its time, or by a stop of the scripts in this frame, can still
        // have its effect.
        if world.get_resource::<M>().is_some_and(Motors::holds_mix) {
            self.send(world, MotorCommand::Stop, at);
        }
        finish_saves(world);
        sleep(stop_wait(self.stopped, now()));
    }
}

/// The rest of `GILRS_STOP_WAIT` after a stop at `stopped`.
pub(crate) fn stop_wait(stopped: Option<Instant>, now: Instant) -> Duration {
    stopped.map_or(Duration::ZERO, |stopped| {
        GILRS_STOP_WAIT.saturating_sub(now.saturating_duration_since(stopped))
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use phi_core::{Time, World};
    use phi_input::{
        stop_vibration, vibrate, InputState, MotorCommand, MotorLevels, Pulse, Vibration,
        VibrationStatus,
    };
    use web_time::Instant;

    use super::{stop_wait, MotorOutput, Motors, GILRS_STOP_WAIT};

    /// Keeps an effect as `GamepadBackend` does: from a start to a stop.
    #[derive(Default)]
    struct FakeMotors {
        held: bool,
        sent: Vec<MotorCommand>,
    }

    impl Motors for FakeMotors {
        fn holds_mix(&self) -> bool {
            self.held
        }

        fn apply(&mut self, command: MotorCommand) {
            match command {
                MotorCommand::Start { .. } => self.held = true,
                MotorCommand::Change { .. } => {}
                MotorCommand::Stop => self.held = false,
            }
            self.sent.push(command);
        }
    }

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn the_wait_is_the_rest_of_the_stop_wait_after_a_stop() {
        let stopped = Instant::now();

        assert_eq!(stop_wait(Some(stopped), stopped + ms(30)), ms(70));
        assert_eq!(stop_wait(Some(stopped), stopped + ms(150)), Duration::ZERO);
        assert_eq!(stop_wait(None, stopped), Duration::ZERO);
    }

    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(Time::default());
        world.insert_resource(InputState::default());
        world.insert_resource(FakeMotors::default());
        let mut vibration = Vibration::default();
        vibration.use_window_host();
        vibration.set_pad(VibrationStatus::Ready);
        world.insert_resource(vibration);
        world
    }

    fn fake(world: &World) -> &FakeMotors {
        world.get_resource::<FakeMotors>().unwrap()
    }

    fn pulse(world: &mut World, seconds: f32) {
        vibrate(
            world,
            Pulse::new(MotorLevels::new(0.5, 0.5).unwrap(), seconds).unwrap(),
        );
    }

    /// Leaves at `at`. Gives the steps of the exit in their order and the wait.
    fn leave(
        output: &mut MotorOutput<FakeMotors>,
        world: &mut World,
        at: Instant,
    ) -> (Vec<&'static str>, Duration) {
        let steps = RefCell::new(Vec::new());
        let wait = RefCell::new(None);
        output.leave(
            world,
            || at,
            |world| {
                let step = if fake(world).held {
                    "saves with a mix"
                } else {
                    "saves"
                };
                steps.borrow_mut().push(step);
            },
            |time| {
                steps.borrow_mut().push("wait");
                *wait.borrow_mut() = Some(time);
            },
        );
        (steps.into_inner(), wait.into_inner().unwrap())
    }

    #[test]
    fn the_game_stops_a_mix_before_the_last_saves_and_waits_for_the_stop_after_them() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        pulse(&mut world, 2.0);
        output.play(start + ms(16), &mut world, true);
        assert!(fake(&world).held);

        let (steps, wait) = leave(&mut output, &mut world, start + ms(32));

        assert_eq!(steps, ["saves", "wait"]);
        assert_eq!(wait, GILRS_STOP_WAIT);
    }

    #[test]
    fn a_stop_of_the_scripts_and_a_quit_in_the_same_frame_wait_for_the_stop() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        pulse(&mut world, 2.0);
        output.play(start + ms(16), &mut world, true);

        stop_vibration(&mut world);
        let (steps, wait) = leave(&mut output, &mut world, start + ms(32));

        assert_eq!(steps, ["saves", "wait"]);
        assert_eq!(wait, GILRS_STOP_WAIT);
    }

    #[test]
    fn a_quit_soon_after_a_stop_of_the_scripts_waits_for_the_rest_of_the_stop_wait() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        pulse(&mut world, 2.0);
        output.play(start + ms(16), &mut world, true);
        stop_vibration(&mut world);
        output.play(start + ms(32), &mut world, true);
        assert!(!fake(&world).held);

        let (_, wait) = leave(&mut output, &mut world, start + ms(62));

        assert_eq!(wait, ms(70));
    }

    #[test]
    fn a_mix_that_ended_by_itself_long_ago_gets_the_whole_stop_wait() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        pulse(&mut world, 0.1);
        output.play(start + ms(16), &mut world, true);
        output.play(start + ms(120), &mut world, true);

        let (_, wait) = leave(&mut output, &mut world, start + Duration::from_secs(10));

        assert_eq!(fake(&world).sent.last(), Some(&MotorCommand::Stop));
        assert_eq!(wait, GILRS_STOP_WAIT);
    }

    #[test]
    fn the_game_does_not_wait_with_no_mix() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        output.play(start + ms(16), &mut world, true);

        let (_, wait) = leave(&mut output, &mut world, start + ms(32));

        assert!(fake(&world).sent.is_empty());
        assert_eq!(wait, Duration::ZERO);
    }

    #[test]
    fn the_game_does_not_wait_after_an_old_stop() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        pulse(&mut world, 2.0);
        output.play(start + ms(16), &mut world, true);
        stop_vibration(&mut world);
        output.play(start + ms(32), &mut world, true);

        let (_, wait) = leave(&mut output, &mut world, start + ms(500));

        assert_eq!(wait, Duration::ZERO);
    }
}
