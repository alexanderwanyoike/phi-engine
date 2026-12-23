use std::marker::PhantomData;
use std::time::Duration;

use phi_core::World;
use phi_input::{GamepadBackend, MotorCommand, MotorLevels, Vibration};
use web_time::Instant;

use crate::vibration_clock::VibrationClock;

/// The gilrs thread reads a stop at its next tick, at most 50 ms later, and writes 0 to the pad
/// in that tick. One more tick is a margin for a late thread. If the process ends before that
/// write, a motor can stay on, on Windows.
pub(crate) const GILRS_STOP_WAIT: Duration = Duration::from_millis(100);

/// The gamepads of a window host. A test gives a fake, so that no test moves a real motor.
pub(crate) trait Motors: 'static {
    fn apply(&mut self, command: MotorCommand);
}

impl Motors for GamepadBackend {
    fn apply(&mut self, command: MotorCommand) {
        GamepadBackend::apply(self, command);
    }
}

/// Plays the pulses of a window host on the gamepads, and stops them when the game ends.
pub(crate) struct MotorOutput<M: Motors = GamepadBackend> {
    clock: VibrationClock,
    /// The time of the last end of a mix, by a stop or at its time.
    mix_ended: Option<Instant>,
    motors: PhantomData<fn() -> M>,
}

impl<M: Motors> MotorOutput<M> {
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            clock: VibrationClock::new(now),
            mix_ended: None,
            motors: PhantomData,
        }
    }

    /// Moves the pulses on, and sends the command to the gamepads.
    pub(crate) fn play(&mut self, now: Instant, world: &mut World, has_window_focus: bool) {
        let mix_played = motors(world) != MotorLevels::ZERO;
        let command = self.clock.advance(now, world, has_window_focus);
        if mix_played && motors(world) == MotorLevels::ZERO {
            self.mix_ended = Some(now);
        }
        if let (Some(command), Some(motors)) = (command, world.get_resource_mut::<M>()) {
            motors.apply(command);
        }
    }

    /// Stops the motors, finishes the last saves, and then waits for the rest of
    /// `GILRS_STOP_WAIT` if a mix ended in that time.
    pub(crate) fn leave(
        &mut self,
        world: &mut World,
        mut now: impl FnMut() -> Instant,
        finish_saves: impl FnOnce(&mut World),
        sleep: impl FnOnce(Duration),
    ) {
        // The closed gate ends the pulses, and `play` sends the stop.
        self.play(now(), world, false);
        // The effect of a mix that ended at its time can still play a tick in the gilrs thread.
        if let Some(motors) = world.get_resource_mut::<M>() {
            motors.apply(MotorCommand::Stop);
        }
        finish_saves(world);
        sleep(stop_wait(self.mix_ended, now()));
    }
}

/// The rest of `GILRS_STOP_WAIT` after a mix that ended at `ended`.
pub(crate) fn stop_wait(ended: Option<Instant>, now: Instant) -> Duration {
    ended.map_or(Duration::ZERO, |ended| {
        GILRS_STOP_WAIT.saturating_sub(now.saturating_duration_since(ended))
    })
}

fn motors(world: &World) -> MotorLevels {
    world
        .get_resource::<Vibration>()
        .map_or(MotorLevels::ZERO, Vibration::motors)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use phi_core::{Time, World};
    use phi_input::{vibrate, InputState, MotorLevels, Pulse, Vibration, VibrationStatus};
    use web_time::Instant;

    use super::{stop_wait, MotorOutput, GILRS_STOP_WAIT};

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    #[test]
    fn the_wait_is_the_rest_of_the_stop_wait_after_the_end_of_a_mix() {
        let ended = Instant::now();

        assert_eq!(stop_wait(Some(ended), ended + ms(30)), ms(70));
        assert_eq!(stop_wait(Some(ended), ended + ms(150)), Duration::ZERO);
        assert_eq!(stop_wait(None, ended), Duration::ZERO);
    }

    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(Time::default());
        world.insert_resource(InputState::default());
        let mut vibration = Vibration::default();
        vibration.use_window_host();
        vibration.set_pad(VibrationStatus::Ready);
        world.insert_resource(vibration);
        world
    }

    fn motors(world: &World) -> MotorLevels {
        world.get_resource::<Vibration>().unwrap().motors()
    }

    /// Leaves at `at`, and gives the motors during the saves and the wait after them.
    fn leave(output: &mut MotorOutput, world: &mut World, at: Instant) -> (MotorLevels, Duration) {
        let during_saves = Cell::new(None);
        let wait = Cell::new(None);
        output.leave(
            world,
            || at,
            |world| during_saves.set(Some(motors(world))),
            |time| wait.set(Some(time)),
        );
        (during_saves.get().unwrap(), wait.get().unwrap())
    }

    #[test]
    fn the_game_stops_a_mix_before_the_last_saves_and_waits_for_the_stop_after_them() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        let levels = MotorLevels::new(0.5, 0.5).unwrap();
        vibrate(&mut world, Pulse::new(levels, 2.0).unwrap());
        output.play(start + ms(16), &mut world, true);
        assert_eq!(motors(&world), levels);

        let (during_saves, wait) = leave(&mut output, &mut world, start + ms(32));

        assert_eq!(during_saves, MotorLevels::ZERO);
        assert_eq!(wait, GILRS_STOP_WAIT);
    }

    #[test]
    fn the_game_waits_for_a_mix_that_ended_by_itself_a_moment_ago() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        vibrate(
            &mut world,
            Pulse::new(MotorLevels::new(0.5, 0.5).unwrap(), 0.1).unwrap(),
        );
        output.play(start + ms(16), &mut world, true);
        output.play(start + ms(120), &mut world, true);
        assert_eq!(motors(&world), MotorLevels::ZERO);

        let (_, wait) = leave(&mut output, &mut world, start + ms(150));

        assert_eq!(wait, ms(70));
    }

    #[test]
    fn the_game_does_not_wait_with_no_mix() {
        let start = Instant::now();
        let mut world = world();
        let mut output = MotorOutput::new(start);
        output.play(start + ms(16), &mut world, true);

        let (_, wait) = leave(&mut output, &mut world, start + ms(500));

        assert_eq!(wait, Duration::ZERO);
    }
}
