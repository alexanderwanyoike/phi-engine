use std::collections::VecDeque;
use std::time::Duration;

use phi_render::FramePresentation;
use web_time::Instant;

const FPS_HISTORY: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct PresentationClock {
    last: Option<Instant>,
    intervals: VecDeque<Duration>,
    elapsed: Duration,
}

impl PresentationClock {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn sample(
        &mut self,
        presentation: FramePresentation,
        started: Instant,
        finished: Instant,
    ) -> Option<(Duration, Duration)> {
        if presentation != FramePresentation::Submitted {
            return None;
        }
        let interval = self
            .last
            .replace(finished)
            .map_or(Duration::ZERO, |previous| finished - previous);
        let average = if interval.is_zero() {
            Duration::ZERO
        } else {
            self.intervals.push_back(interval);
            self.elapsed += interval;
            while let Some(oldest) = self.intervals.front() {
                if self.elapsed - *oldest < FPS_HISTORY {
                    break;
                }
                self.elapsed -= *oldest;
                self.intervals.pop_front();
            }
            self.elapsed.div_f64(self.intervals.len() as f64)
        };
        Some((average, finished - started))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_render::FramePresentation;
    use web_time::Instant;

    use super::PresentationClock;

    #[test]
    fn recent_frames_smooth_a_slow_frame_and_forget_older_intervals() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut clock = PresentationClock::default();
        let mut submit = |millis| {
            clock
                .sample(FramePresentation::Submitted, at(millis), Duration::ZERO)
                .unwrap()
                .0
        };

        assert_eq!(submit(0), Duration::ZERO);
        assert_eq!(submit(10), Duration::from_millis(10));
        assert_eq!(submit(40), Duration::from_millis(20));

        for millis in (90..=590).step_by(50) {
            submit(millis);
        }
        assert_eq!(submit(640), Duration::from_millis(50));
    }

    #[test]
    fn restoring_a_window_does_not_count_the_hidden_interval() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut clock = PresentationClock::default();
        clock.sample(
            FramePresentation::Submitted,
            at(2),
            Duration::from_millis(2),
        );
        clock.sample(
            FramePresentation::Submitted,
            at(18),
            Duration::from_millis(2),
        );

        clock.reset();
        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(10_002),
                Duration::from_millis(2)
            ),
            Some((Duration::ZERO, Duration::from_millis(2)))
        );
        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(10_026),
                Duration::from_millis(2)
            ),
            Some((Duration::from_millis(24), Duration::from_millis(2)))
        );
    }

    #[test]
    fn cpu_work_excludes_time_waiting_for_presentation() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut clock = PresentationClock::default();

        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(25),
                Duration::from_millis(5)
            ),
            Some((Duration::ZERO, Duration::from_millis(5)))
        );
        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(45),
                Duration::from_millis(3)
            ),
            Some((Duration::from_millis(20), Duration::from_millis(3)))
        );
    }

    #[test]
    fn skipped_frames_do_not_replace_the_last_presentation() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut clock = PresentationClock::default();

        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(2),
                Duration::from_millis(2)
            ),
            Some((Duration::ZERO, Duration::from_millis(2)))
        );
        assert_eq!(
            clock.sample(FramePresentation::Skipped, at(17), Duration::from_millis(1)),
            None
        );
        assert_eq!(
            clock.sample(
                FramePresentation::Submitted,
                at(35),
                Duration::from_millis(3)
            ),
            Some((Duration::from_millis(33), Duration::from_millis(3)))
        );
    }
}
