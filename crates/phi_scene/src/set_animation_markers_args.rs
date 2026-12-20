use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{MarkerTimes, ModelPath};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetAnimationMarkersArgs {
    pub id: u64,
    pub clip: String,
    /// The clip file. `None` is the placed model.
    #[serde(default)]
    pub from: Option<ModelPath>,
    /// Replaces all the markers of the clip. An empty map removes them.
    pub markers: BTreeMap<String, MarkerTimes>,
}
