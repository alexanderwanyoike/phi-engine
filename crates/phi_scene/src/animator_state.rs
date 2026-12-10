use serde::{Deserialize, Serialize};

/// Read-only snapshot of the model's active animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimatorState {
    pub model: String,
    pub clip: Option<String>,
    pub from: Option<String>,
    pub time: f32,
    pub length: f32,
    pub speed: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    pub finished: bool,
}
