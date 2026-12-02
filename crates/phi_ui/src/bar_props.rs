use serde::{Deserialize, Serialize};

use crate::UiColor;

/// The properties of a bar, such as an oil level. Lengths are in UI units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarProps {
    /// The filled part, from 0 to 1.
    pub value: f32,
    pub width: f32,
    pub height: f32,
    pub fill: UiColor,
    pub track: UiColor,
}
