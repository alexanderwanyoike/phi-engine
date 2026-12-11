use serde::{Deserialize, Serialize};

/// Read-only snapshot of one animation layer and the clip that it plays.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimationLayerState {
    pub name: String,
    pub bones: Vec<String>,
    pub weight: f32,
    pub clip: Option<String>,
    pub from: Option<String>,
    pub time: f32,
    pub length: f32,
    pub speed: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    pub finished: bool,
}
