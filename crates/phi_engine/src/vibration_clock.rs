use phi_core::World;
use phi_input::{MotorCommand, PulseGate, Vibration};
use web_time::Instant;

/// Moves the pulses of a window host on with the real time. `Time.delta` has a limit in a slow
/// frame, and a hidden window draws no frame, so neither of them can end a pulse on time.
#[derive(Debug)]
pub(crate) struct VibrationClock {
    last: Instant,
}

impl VibrationClock {
    pub(crate) fn new(now: Instant) -> Self {
        Self { last: now }
    }

    /// The command for the gamepad after the time since the last call.
    pub(crate) fn advance(
        &mut self,
        now: Instant,
        world: &mut World,
        has_window_focus: bool,
    ) -> Option<MotorCommand> {
        let elapsed = now.saturating_duration_since(self.last);
        self.last = now;
        let gate = if has_window_focus {
            PulseGate::of(world)
        } else {
            PulseGate::Closed
        };
        world
            .get_resource_mut::<Vibration>()?
            .advance(elapsed, gate)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_core::{Time, World};
    use phi_input::{
        vibrate, InputState, MotorCommand, MotorLevels, Pulse, Vibration, VibrationStatus,
    };
    use web_time::Instant;

    use super::VibrationClock;
    use crate::focus_pause::FocusPause;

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

    fn levels() -> MotorLevels {
        MotorLevels::new(0.5, 0.5).unwrap()
    }

    fn motors(world: &World) -> MotorLevels {
        world.get_resource::<Vibration>().unwrap().motors()
    }

    #[test]
    fn a_slow_frame_does_not_make_a_pulse_longer() {
        let start = Instant::now();
        let mut world = world();
        let mut clock = VibrationClock::new(start);
        vibrate(&mut world, Pulse::new(levels(), 0.1).unwrap());
        assert_eq!(
            clock.advance(start + Duration::from_millis(16), &mut world, true),
            Some(MotorCommand::Start {
                levels: levels(),
                seconds: 0.1
            })
        );

        // A frame of 0.2 s, where `Time.delta` would be 0.05 s.
        clock.advance(start + Duration::from_millis(216), &mut world, true);

        assert_eq!(motors(&world), MotorLevels::ZERO);
    }

    #[test]
    fn a_window_that_never_had_the_focus_plays_no_pulse() {
        let start = Instant::now();
        let mut world = world();
        let mut focus = FocusPause::default();
        focus.set_focused(&mut world, false);
        let mut clock = VibrationClock::new(start);

        vibrate(&mut world, Pulse::new(levels(), 1.0).unwrap());
        let command = clock.advance(
            start + Duration::from_millis(16),
            &mut world,
            focus.has_window_focus(),
        );

        assert_eq!(command, None);
        assert_eq!(motors(&world), MotorLevels::ZERO);
    }

    /// A focused window that plays a pulse of 1 s.
    fn playing(focus: &mut FocusPause, world: &mut World, start: Instant) -> VibrationClock {
        focus.set_focused(world, true);
        let mut clock = VibrationClock::new(start);
        vibrate(world, Pulse::new(levels(), 1.0).unwrap());
        clock.advance(
            start + Duration::from_millis(16),
            world,
            focus.has_window_focus(),
        );
        assert_eq!(motors(world), levels());
        clock
    }

    #[test]
    fn a_lost_focus_stops_the_pulses() {
        let start = Instant::now();
        let mut world = world();
        let mut focus = FocusPause::default();
        let mut clock = playing(&mut focus, &mut world, start);

        focus.set_focused(&mut world, false);
        let command = clock.advance(
            start + Duration::from_millis(32),
            &mut world,
            focus.has_window_focus(),
        );

        assert_eq!(command, Some(MotorCommand::Stop));
    }

    #[cfg(feature = "live_tools")]
    #[test]
    fn a_lost_focus_stops_the_pulses_also_when_a_tool_controls_the_game() {
        let start = Instant::now();
        let mut world = world();
        let mut focus = FocusPause::remote_controlled();
        let mut clock = playing(&mut focus, &mut world, start);

        focus.set_focused(&mut world, false);
        let command = clock.advance(
            start + Duration::from_millis(32),
            &mut world,
            focus.has_window_focus(),
        );

        assert_eq!(world.get_resource::<Time>().unwrap().paused, None);
        assert_eq!(command, Some(MotorCommand::Stop));
    }
}
