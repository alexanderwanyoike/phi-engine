use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{ClockSpan, MarkerTimes};

/// A name at a time of a clip, in seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipMarker {
    pub time: f32,
    pub name: Arc<str>,
}

/// The markers of one clip, sorted by time, then by name in byte order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClipMarkers(Vec<ClipMarker>);

impl ClipMarkers {
    pub(crate) fn from_times(markers: &BTreeMap<String, MarkerTimes>) -> Self {
        let mut list: Vec<_> = markers
            .iter()
            .flat_map(|(name, times)| {
                let name: Arc<str> = Arc::from(name.as_str());
                times.as_slice().iter().map(move |&time| ClipMarker {
                    time,
                    name: Arc::clone(&name),
                })
            })
            .collect();
        list.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.name.cmp(&b.name)));
        Self(list)
    }

    /// Each name with one time as a number and more times as a list in time order.
    pub(crate) fn to_times(&self) -> BTreeMap<String, MarkerTimes> {
        let mut grouped: BTreeMap<String, Vec<f32>> = BTreeMap::new();
        for marker in &self.0 {
            grouped
                .entry(marker.name.to_string())
                .or_default()
                .push(marker.time);
        }
        grouped
            .into_iter()
            .map(|(name, times)| {
                let times = match times.as_slice() {
                    [time] => MarkerTimes::One(*time),
                    _ => MarkerTimes::Many(times),
                };
                (name, times)
            })
            .collect()
    }

    /// The markers that a span passed, in clock order. A span includes its start. It includes
    /// its end only where the clip ends, so the next span gives the marker at its start one
    /// time. A marker after `length`, as after a reload of a shorter clip, never fires.
    pub fn passed(&self, span: ClockSpan, length: f32) -> impl Iterator<Item = &ClipMarker> {
        let within = move |from: f32, to: f32, to_included: bool| {
            self.0.iter().filter(move |marker| {
                from <= marker.time && (marker.time < to || to_included && marker.time == to)
            })
        };
        let (first_end, ends) = if span.wraps == 0 {
            (span.end, span.reached_end)
        } else {
            (length, true)
        };
        let full_cycles = span.wraps.saturating_sub(1) as usize;
        let last = (span.wraps > 0).then(|| within(0.0, span.end, false));
        within(span.start, first_end, ends)
            .chain(
                std::iter::repeat_with(move || within(0.0, length, true))
                    .take(full_cycles)
                    .flatten(),
            )
            .chain(last.into_iter().flatten())
    }

    pub fn iter(&self) -> impl Iterator<Item = &ClipMarker> {
        self.0.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn markers(times: &[f32]) -> ClipMarkers {
        let names = BTreeMap::from([("m".to_owned(), MarkerTimes::Many(times.to_vec()))]);
        ClipMarkers::from_times(&names)
    }

    fn passed(times: &[f32], span: (f32, f32, u32, bool), length: f32) -> Vec<f32> {
        let (start, end, wraps, reached_end) = span;
        let span = ClockSpan {
            start,
            end,
            wraps,
            reached_end,
        };
        markers(times)
            .passed(span, length)
            .map(|marker| marker.time)
            .collect()
    }

    const TIMES: [f32; 4] = [0.0, 0.25, 0.5, 1.0];

    #[test]
    fn a_span_with_no_wrap_ends_before_its_end() {
        assert_eq!(passed(&TIMES, (0.25, 0.5, 0, false), 1.0), [0.25]);
        assert_eq!(passed(&TIMES, (0.0, 0.25, 0, false), 1.0), [0.0]);
    }

    #[test]
    fn a_clip_that_reaches_its_end_includes_the_end() {
        assert_eq!(passed(&TIMES, (0.75, 1.0, 0, true), 1.0), [1.0]);
    }

    #[test]
    fn a_wrap_includes_the_end_and_then_starts_at_0() {
        assert_eq!(passed(&TIMES, (0.75, 0.3, 1, false), 1.0), [1.0, 0.0, 0.25]);
    }

    #[test]
    fn a_step_that_ends_at_exactly_0_after_a_wrap_fires_0_in_the_next_step() {
        assert_eq!(passed(&TIMES, (0.75, 0.0, 1, false), 1.0), [1.0]);
        assert_eq!(passed(&TIMES, (0.0, 0.25, 0, false), 1.0), [0.0]);
    }

    #[test]
    fn many_wraps_fire_all_markers_for_each_full_cycle() {
        assert_eq!(
            passed(&TIMES, (0.75, 0.1, 3, false), 1.0),
            [1.0, 0.0, 0.25, 0.5, 1.0, 0.0, 0.25, 0.5, 1.0, 0.0]
        );
    }

    #[test]
    fn a_marker_after_the_length_never_fires() {
        assert_eq!(
            passed(&[0.5, 1.5], (0.75, 1.0, 0, true), 1.0),
            Vec::<f32>::new()
        );
        assert_eq!(passed(&[0.5, 1.5], (0.75, 0.6, 2, false), 1.0), [0.5, 0.5]);
    }
}
