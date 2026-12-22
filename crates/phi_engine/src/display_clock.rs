use phi_render::DisplayControl;
use web_time::Instant;

/// Gives the timer of a display change the real time.
///
/// The host advances it also before each request of a tool. Without this, a change in a window
/// that was hidden for a minute would lose that minute.
#[derive(Debug)]
pub(crate) struct DisplayClock {
    last: Instant,
}

impl DisplayClock {
    pub(crate) fn new(now: Instant) -> Self {
        Self { last: now }
    }

    pub(crate) fn advance(&mut self, now: Instant, display: &mut DisplayControl) {
        display.advance(now.saturating_duration_since(self.last));
        self.last = now;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_render::{
        Confirm, DisplayChange, DisplayControl, DisplayPatch, RevertReason, WindowMode,
    };
    use web_time::Instant;

    use super::DisplayClock;

    #[test]
    fn a_display_change_ends_after_its_real_time() {
        let start = Instant::now();
        let after = |seconds| start + Duration::from_secs(seconds);
        let mut display = DisplayControl::default();
        let mut clock = DisplayClock::new(start);
        let patch = DisplayPatch {
            window_mode: Some(WindowMode::Borderless),
            ..DisplayPatch::default()
        };

        // The time before the change does not count.
        clock.advance(after(60), &mut display);
        display.apply(&patch, Confirm::default()).unwrap();
        clock.advance(after(70), &mut display);
        assert_eq!(
            display.change(),
            DisplayChange::Waiting { seconds_left: 5.0 }
        );

        clock.advance(after(75), &mut display);
        assert_eq!(
            display.change(),
            DisplayChange::Reverted {
                reason: RevertReason::Timeout
            }
        );
    }
}
