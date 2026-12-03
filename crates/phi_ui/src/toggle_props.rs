use serde::{Deserialize, Serialize};

use crate::UiColor;

/// The properties of a toggle, such as Sound on or off. Its children are its label. A check
/// mark in its box shows that it is on, so the player does not need to see a colour.
/// Lengths are in UI units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToggleProps {
    pub value: bool,
    pub background: UiColor,
    /// The colour of the box and the check mark.
    pub color: UiColor,
    pub corner_radius: f32,
    /// The space between the edge of the toggle and its label and box.
    pub padding: f32,
}
