use serde::{Deserialize, Serialize};

use crate::{FontPath, TextOutline, TextSize, UiColor};

/// The properties of a text element. The layout gives it the size of its shaped text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextProps {
    #[serde(rename = "text")]
    pub content: String,
    /// The path of a font file of `[ui] fonts` in phi.toml. None is the engine font.
    #[serde(default)]
    pub font: Option<FontPath>,
    pub size: TextSize,
    pub color: UiColor,
    #[serde(default)]
    pub outline: Option<TextOutline>,
}

impl TextProps {
    /// Gives the reason why the values do not make a text.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        self.size.check()?;
        self.outline.as_ref().map_or(Ok(()), TextOutline::check)
    }
}
