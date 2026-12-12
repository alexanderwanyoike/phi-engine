use serde::{Deserialize, Serialize};

/// Adds a named layer to an animator, or changes one. A field that is not given keeps its value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetAnimationLayerArgs {
    pub id: u64,
    pub layer: String,
    /// Node names of the model. A new layer needs one or more.
    #[serde(default)]
    pub bones: Option<Vec<String>>,
    /// From 0 to 1. A new layer has a weight of 1.
    #[serde(default)]
    pub weight: Option<f32>,
}
