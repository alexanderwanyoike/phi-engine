use std::num::NonZeroU32;
use std::time::{Duration, Instant};

/// Holds each frame until the frame limit of the player lets it start.
pub(crate) struct FramePacer {
    interval: Option<Duration>,
    next_start: Option<Instant>,
}

impl FramePacer {
    pub(crate) fn new(limit: Option<NonZeroU32>) -> Self {
        let mut pacer = Self {
            interval: None,
            next_start: None,
        };
        pacer.set_limit(limit, None);
        pacer
    }

    pub(crate) fn set_limit(
        &mut self,
        limit: Option<NonZeroU32>,
        software_refresh_millihertz: Option<NonZeroU32>,
    ) {
        let requested = limit.map(|limit| Duration::from_secs(1) / limit.get());
        let refresh =
            software_refresh_millihertz.map(|rate| Duration::from_secs(1000) / rate.get());
        let interval = requested.max(refresh);
        if interval != self.interval {
            self.interval = interval;
            self.next_start = None;
        }
    }

    /// Waits until the next frame can start. With no limit, it does not wait.
    pub(crate) fn wait(&mut self) {
        if let Some(start) = self.next_start {
            // docs/RENDERING.md (Display Settings) gives the reason for spin_sleep.
            spin_sleep::sleep_until(start);
        }
        self.start_frame(Instant::now());
    }

    /// Plans the next frame after a frame that starts at `now`. With no limit, there is no plan.
    fn start_frame(&mut self, now: Instant) {
        self.next_start = self
            .interval
            .map(|interval| next_start(self.next_start, now, interval));
    }
}

/// The start of the next frame after a frame that starts at `now`, with the plan rule of
/// docs/RENDERING.md (Display Settings).
fn next_start(planned: Option<Instant>, now: Instant, interval: Duration) -> Instant {
    match planned {
        Some(planned) if now.saturating_duration_since(planned) < interval => planned + interval,
        _ => now + interval,
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::{Duration, Instant};

    use super::{next_start, FramePacer};

    const INTERVAL: Duration = Duration::from_millis(8);

    #[test]
    fn software_vsync_waits_at_the_monitor_refresh_rate() {
        let mut pacer = FramePacer::new(None);
        pacer.set_limit(None, NonZeroU32::new(59_940));
        assert_eq!(pacer.interval, Some(Duration::from_secs(1000) / 59_940));
    }

    #[test]
    fn software_vsync_keeps_a_slower_player_limit() {
        let mut pacer = FramePacer::new(None);
        pacer.set_limit(NonZeroU32::new(30), NonZeroU32::new(60_000));
        assert_eq!(pacer.interval, Some(Duration::from_secs(1) / 30));

        pacer.set_limit(None, None);
        assert_eq!(pacer.interval, None);
    }

    #[test]
    fn the_first_frame_plans_the_next_frame_one_interval_later() {
        let now = Instant::now();

        assert_eq!(next_start(None, now, INTERVAL), now + INTERVAL);
    }

    #[test]
    fn a_frame_that_starts_a_little_late_keeps_the_plan() {
        let planned = Instant::now();
        let now = planned + Duration::from_millis(1);

        assert_eq!(next_start(Some(planned), now, INTERVAL), planned + INTERVAL);
    }

    #[test]
    fn a_frame_that_starts_a_full_interval_late_makes_a_new_plan() {
        let planned = Instant::now();
        let now = planned + Duration::from_millis(50);

        assert_eq!(next_start(Some(planned), now, INTERVAL), now + INTERVAL);
    }

    #[test]
    fn a_limit_of_200_plans_each_frame_5_ms_after_the_last() {
        let mut pacer = FramePacer::new(NonZeroU32::new(200));
        let first = Instant::now();
        pacer.start_frame(first);

        for frame in 1..=40 {
            let planned = pacer.next_start.expect("a limit plans the next frame");
            assert_eq!(planned, first + Duration::from_millis(5) * frame);
            pacer.start_frame(planned);
        }
    }

    #[test]
    fn a_limit_of_200_holds_40_frames_for_at_least_200_ms() {
        let mut pacer = FramePacer::new(NonZeroU32::new(200));
        // The clock starts before the first frame, so a busy computer can make the time longer, but
        // never shorter.
        let start = Instant::now();
        pacer.wait();

        for _ in 0..40 {
            pacer.wait();
        }

        let elapsed = start.elapsed();
        assert!(
            elapsed >= Duration::from_millis(200),
            "too fast: {elapsed:?}"
        );
    }

    #[test]
    fn no_limit_plans_no_wait() {
        let mut pacer = FramePacer::new(None);

        pacer.start_frame(Instant::now());

        assert_eq!(pacer.next_start, None);
    }

    #[test]
    fn a_new_limit_applies_to_the_next_frame() {
        let mut pacer = FramePacer::new(NonZeroU32::new(10));
        let first = Instant::now();
        pacer.start_frame(first);
        pacer.set_limit(NonZeroU32::new(500), None);

        // The new limit removes the plan of the old limit, 100 ms after the first frame.
        assert_eq!(pacer.next_start, None);
        let second = first + Duration::from_millis(1);
        pacer.start_frame(second);
        assert_eq!(pacer.next_start, Some(second + Duration::from_millis(2)));
    }

    #[test]
    fn the_same_limit_again_keeps_the_plan() {
        // The window host gives the limit at each frame.
        let mut pacer = FramePacer::new(NonZeroU32::new(10));
        let first = Instant::now();
        pacer.start_frame(first);

        pacer.set_limit(NonZeroU32::new(10), None);

        assert_eq!(pacer.next_start, Some(first + Duration::from_millis(100)));
    }
}
