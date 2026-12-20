use phi_scene::{ClockSpan, Playback, PlayingClip};

fn advance(main: &mut PlayingClip, length: f32, dt: f32) -> Option<ClockSpan> {
    let delta = f64::from(dt) * f64::from(main.speed);
    let moved = step(main.time, delta, length, main.looped);
    main.time = moved.time;
    main.last_step = moved.last_step;
    moved.span
}

/// The result of one clock move.
struct ClockStep {
    time: f32,
    /// The clip time that the step moved. Render interpolation goes back by this amount.
    last_step: f32,
    span: Option<ClockSpan>,
}

/// Moves a clock at the stored `time` by `delta` seconds. A time after the end of a reloaded
/// shorter clip starts at the end.
fn step(time: f32, delta: f64, length: f32, looped: bool) -> ClockStep {
    let old = time.min(length);
    let sum = f64::from(old) + delta;
    let (time, last_step, wraps) = if looped && length > 0.0 && delta > 0.0 {
        let length = f64::from(length);
        let time = sum.rem_euclid(length) as f32;
        (time, delta as f32, (sum / length).floor() as u32)
    } else {
        let time = sum.min(f64::from(length)) as f32;
        (time, time - old, 0)
    };
    let span = (length > 0.0 && delta > 0.0 && (looped || old < length)).then_some(ClockSpan {
        start: old,
        end: time,
        wraps,
        reached_end: !looped && time == length,
    });
    ClockStep {
        time,
        last_step,
        span,
    }
}

pub(crate) fn render_time(main: &PlayingClip, length: f32, fraction: f32) -> f32 {
    let time =
        f64::from(main.time.min(length)) - f64::from(1.0 - fraction) * f64::from(main.last_step);
    if main.looped && length > 0.0 && main.last_step > 0.0 {
        time.rem_euclid(f64::from(length)) as f32
    } else {
        time.clamp(0.0, f64::from(length)) as f32
    }
}

/// Gives the span of the main clip. There is no span with no main clip, at speed 0, for a length
/// of 0, for a finished clip that does not loop and for a clip that is not loaded. `length` gives
/// the current asset length of a clip, or `None` while the clip is not loaded.
pub(crate) fn advance_playback(
    playback: &mut Playback,
    dt: f32,
    length: impl Fn(&PlayingClip) -> Option<f32>,
) -> Option<ClockSpan> {
    let span = playback.main.as_mut().and_then(|main| {
        let length = length(main)?;
        advance(main, length, dt)
    });
    playback.advance_fades(dt, |playing| {
        if let Some(length) = length(playing) {
            advance(playing, length, dt);
        }
    });
    span
}

#[cfg(test)]
mod tests {
    use phi_scene::ClockSpan;

    use super::step;

    fn moved(time: f32, delta: f64, length: f32, looped: bool) -> (f32, Option<ClockSpan>) {
        let moved = step(time, delta, length, looped);
        (moved.time, moved.span)
    }

    fn span(start: f32, end: f32, wraps: u32, reached_end: bool) -> Option<ClockSpan> {
        Some(ClockSpan {
            start,
            end,
            wraps,
            reached_end,
        })
    }

    #[test]
    fn a_looped_clock_that_passes_its_end_gives_one_wrap() {
        assert_eq!(
            moved(0.75, 0.5, 1.0, true),
            (0.25, span(0.75, 0.25, 1, false))
        );
    }

    #[test]
    fn a_looped_clock_can_pass_its_end_many_times_in_one_step() {
        assert_eq!(
            moved(0.5, 2.75, 1.0, true),
            (0.25, span(0.5, 0.25, 3, false))
        );
    }

    #[test]
    fn a_clock_inside_its_clip_gives_a_span_with_no_wrap() {
        assert_eq!(
            moved(0.25, 0.5, 1.0, true),
            (0.75, span(0.25, 0.75, 0, false))
        );
        assert_eq!(
            moved(0.25, 0.5, 1.0, false),
            (0.75, span(0.25, 0.75, 0, false))
        );
    }

    #[test]
    fn a_clip_that_does_not_loop_reaches_its_end_one_time() {
        assert_eq!(
            moved(0.75, 0.5, 1.0, false),
            (1.0, span(0.75, 1.0, 0, true))
        );
        assert_eq!(moved(1.0, 0.5, 1.0, false), (1.0, None));
    }

    #[test]
    fn a_clock_at_speed_zero_or_with_no_length_gives_no_span() {
        assert_eq!(moved(0.5, 0.0, 1.0, true), (0.5, None));
        assert_eq!(moved(0.5, 0.0, 1.0, false), (0.5, None));
        assert_eq!(moved(0.0, 0.5, 0.0, true), (0.0, None));
    }

    #[test]
    fn an_end_that_rounds_up_to_the_length_wraps_in_the_next_step() {
        let delta = 0.499_999_99;
        assert_eq!((0.5 + delta) as f32, 1.0, "the sum must round up in f32");

        assert_eq!(
            moved(0.5, delta, 1.0, true),
            (1.0, span(0.5, 1.0, 0, false))
        );
        assert_eq!(
            moved(1.0, 0.25, 1.0, true),
            (0.25, span(1.0, 0.25, 1, false))
        );
    }

    #[test]
    fn a_time_after_the_end_of_a_reloaded_shorter_clip_starts_at_the_end() {
        assert_eq!(
            moved(1.5, 0.25, 1.0, true),
            (0.25, span(1.0, 0.25, 1, false))
        );
        assert_eq!(moved(1.5, 0.25, 1.0, false), (1.0, None));
    }
}
