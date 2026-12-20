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

    /// The markers that a span passed, in clock order. A span ends before its end time.
    pub fn passed(&self, span: ClockSpan) -> impl Iterator<Item = &ClipMarker> {
        self.0
            .iter()
            .filter(move |marker| span.start <= marker.time && marker.time < span.end)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ClipMarker> {
        self.0.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
