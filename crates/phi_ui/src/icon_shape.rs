use serde::{Deserialize, Serialize};

/// The simple shapes that an icon can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IconShape {
    Circle,
    Square,
    Diamond,
    Triangle,
    Check,
}
