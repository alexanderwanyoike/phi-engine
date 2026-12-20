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
    /// The text in a bloom layer draws with its colour times this value, so a value above 1
    /// glows. A value below 1 makes the text darker. Layers without bloom and Basic ignore it.
    #[serde(default = "TextProps::default_emissive")]
    pub emissive: f32,
}

impl TextProps {
    /// The emissive value that draws the text with its own colour.
    pub const DEFAULT_EMISSIVE: f32 = 1.0;

    fn default_emissive() -> f32 {
        Self::DEFAULT_EMISSIVE
    }
}
