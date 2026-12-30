use serde::{Deserialize, Serialize};

/// The values that a game gives a piece of cloth over its file values, with `SetCloth`. A value
/// that is not given keeps the file value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClothPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch_stiffness: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend_stiffness: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damping: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mass: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Vec<String>>,
}
