use serde::{Deserialize, Serialize};

use crate::UiColor;

/// The properties of a button. Its children are its label. Lengths are in UI units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ButtonProps {
    /// A disabled button cannot take the focus or be pressed.
    pub disabled: bool,
    pub background: UiColor,
    pub corner_radius: f32,
    /// The space between the edge of the button and its label.
    pub padding: f32,
}
