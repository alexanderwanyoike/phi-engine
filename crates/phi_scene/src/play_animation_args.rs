use serde::{Deserialize, Serialize};

use crate::ModelPath;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayAnimationArgs {
    pub id: u64,
    pub clip: String,
    #[serde(default)]
    pub from: Option<ModelPath>,
    #[serde(default)]
    pub crossfade: f32,
    #[serde(default = "normal_speed")]
    pub speed: f32,
    #[serde(rename = "loop", default)]
    pub looped: bool,
    #[serde(default)]
    pub time: Option<f32>,
    /// The name of a layer, or `None` for the base.
    #[serde(default)]
    pub layer: Option<String>,
}

fn normal_speed() -> f32 {
    1.0
}
