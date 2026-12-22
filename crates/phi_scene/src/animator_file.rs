use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ModelPath;

/// Marker names and their times, by clip name.
pub type ClipMarkerTimes = BTreeMap<String, BTreeMap<String, MarkerTimes>>;

/// The `animator` field of a model placement.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorFile {
    /// Clip name, then marker name. Clips of the placed model.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub markers: ClipMarkerTimes,
    /// Clip file, then clip name, then marker name. Clips of other files (the `from` option of play).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub clip_files: BTreeMap<ModelPath, ClipMarkerTimes>,
}

/// One time or a list of times, in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MarkerTimes {
    One(f32),
    Many(Vec<f32>),
}

impl MarkerTimes {
    pub fn as_slice(&self) -> &[f32] {
        match self {
            Self::One(time) => std::slice::from_ref(time),
            Self::Many(times) => times,
        }
    }
}
