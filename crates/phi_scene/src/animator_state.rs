use serde::{Deserialize, Serialize};

use crate::AnimationLayerState;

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
    /// From the bottom to the top.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layers: Vec<AnimationLayerState>,
}

impl AnimatorState {
    pub fn idle(model: &crate::ModelPath) -> Self {
        Self {
            model: model.to_string(),
            clip: None,
            from: None,
            time: 0.0,
            length: 0.0,
            speed: 1.0,
            looped: false,
            finished: false,
            layers: Vec::new(),
        }
    }
}
