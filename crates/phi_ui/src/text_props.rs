use serde::{Deserialize, Serialize};

use crate::{TextSize, UiColor};

/// The properties of a text element. The layout gives it the size of its shaped text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextProps {
    #[serde(rename = "text")]
    pub content: String,
    pub size: TextSize,
    pub color: UiColor,
}
