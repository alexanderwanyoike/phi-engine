use std::time::Duration;

use phi_render::FramePresentation;
use web_time::Instant;

#[derive(Default)]
pub(crate) struct PresentationClock {
    last: Option<Instant>,
}

impl PresentationClock {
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
        Some((interval, finished - started))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use phi_render::FramePresentation;
    use web_time::Instant;

    use super::PresentationClock;

    #[test]
    fn skipped_frames_do_not_replace_the_last_presentation() {
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut clock = PresentationClock::default();

        assert_eq!(
            clock.sample(FramePresentation::Submitted, at(0), at(2)),
            Some((Duration::ZERO, Duration::from_millis(2)))
        );
        assert_eq!(
            clock.sample(FramePresentation::Skipped, at(16), at(17)),
            None
        );
        assert_eq!(
            clock.sample(FramePresentation::Submitted, at(32), at(35)),
            Some((Duration::from_millis(33), Duration::from_millis(3)))
        );
    }
}
