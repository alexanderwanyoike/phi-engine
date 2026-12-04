use std::num::NonZeroU32;
use std::time::{Duration, Instant};

/// Holds each frame until the frame limit of the player lets it start.
pub(crate) struct FramePacer {
    interval: Option<Duration>,
    next_start: Option<Instant>,
}

impl FramePacer {
    pub(crate) fn new(limit: Option<NonZeroU32>) -> Self {
        let _ = limit;
        todo!()
    }

    pub(crate) fn set_limit(&mut self, limit: Option<NonZeroU32>) {
        let _ = limit;
        todo!()
    }

    /// Waits until the next frame can start. With no limit, it does not wait.
    pub(crate) fn wait(&mut self) {
        todo!()
    }
}

/// The start of the next frame after a frame that starts at `now`.
fn next_start(planned: Option<Instant>, now: Instant, interval: Duration) -> Instant {
    let _ = (planned, now, interval);
    todo!()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::{Duration, Instant};

    use super::{next_start, FramePacer};

    const INTERVAL: Duration = Duration::from_millis(8);

    #[test]
    fn the_first_frame_plans_the_next_frame_one_interval_later() {
        let now = Instant::now();

        assert_eq!(next_start(None, now, INTERVAL), now + INTERVAL);
    }

    #[test]
    fn a_frame_that_starts_a_little_late_keeps_the_plan() {
        // The next frame is shorter, so the frame rate stays at the limit.
        let planned = Instant::now();
        let now = planned + Duration::from_millis(1);

        assert_eq!(next_start(Some(planned), now, INTERVAL), planned + INTERVAL);
    }

    #[test]
    fn a_frame_that_starts_a_full_interval_late_makes_a_new_plan() {
        // After a long frame, such as a scene load, the frames do not run at once to catch up.
        let planned = Instant::now();
        let now = planned + Duration::from_millis(50);

        assert_eq!(next_start(Some(planned), now, INTERVAL), now + INTERVAL);
    }

    #[test]
    fn a_limit_of_200_gives_200_frames_in_each_second() {
        let mut pacer = FramePacer::new(NonZeroU32::new(200));
        pacer.wait();
        let start = Instant::now();

        for _ in 0..40 {
            pacer.wait();
        }

        // 40 frames at 200 fps take 200 ms. A busy computer can make the wait longer, not shorter.
        let elapsed = start.elapsed();
        assert!(elapsed >= Duration::from_millis(195), "too fast: {elapsed:?}");
        assert!(elapsed < Duration::from_millis(300), "too slow: {elapsed:?}");
    }

    #[test]
    fn no_limit_does_not_wait() {
        let mut pacer = FramePacer::new(None);
        let start = Instant::now();

        for _ in 0..1000 {
            pacer.wait();
        }

        assert!(start.elapsed() < Duration::from_millis(50));
    }

    #[test]
    fn a_new_limit_applies_to_the_next_frame() {
        let mut pacer = FramePacer::new(NonZeroU32::new(10));
        pacer.wait();
        pacer.set_limit(NonZeroU32::new(500));
        let start = Instant::now();

        pacer.wait();
        pacer.wait();

        // The old limit holds the frame for 100 ms.
        assert!(start.elapsed() < Duration::from_millis(20));
    }
}
