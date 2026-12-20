use serde::{Deserialize, Serialize};

use crate::{FontPath, SizeToken, UiColor};

/// The properties of a text element. The layout gives it the size of its shaped text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextProps {
    #[serde(rename = "text")]
    pub content: String,
    /// The path of a font file of `[ui] fonts` in phi.toml. None is the engine font.
    #[serde(default)]
    pub font: Option<FontPath>,
    pub size: SizeToken,
    pub color: UiColor,
}
