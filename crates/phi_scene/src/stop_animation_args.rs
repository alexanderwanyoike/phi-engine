use serde::{Deserialize, Serialize};

/// Fades the clip of a layer out to the pose below. The base has no stop.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopAnimationArgs {
    pub id: u64,
    pub layer: String,
    /// Seconds. 0 removes the clip at once.
    #[serde(default)]
    pub crossfade: f32,
}
