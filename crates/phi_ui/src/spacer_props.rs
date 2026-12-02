use serde::{Deserialize, Serialize};

/// Empty space in a row or a column. Lengths are in UI units.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpacerProps {
    /// The length along the direction of the parent.
    pub size: f32,
    /// Also takes the free space of the parent.
    pub grow: bool,
}
