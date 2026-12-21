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
    /// The text in a bloom layer draws with its colour times this value, so a value above 1
    /// glows. A value below 1 makes the text darker. Layers without bloom and Basic ignore it.
    #[serde(default = "TextProps::default_emissive")]
    pub emissive: f32,
}

impl TextProps {
    /// The emissive value that draws the text with its own colour.
    pub const DEFAULT_EMISSIVE: f32 = 1.0;

    /// Gives the reason why the values do not make a text.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        self.size.check()?;
        if !self.emissive.is_finite() || self.emissive < 0.0 {
            return Err("emissive needs a finite value of 0 or more, such as 4");
        }
        self.outline.as_ref().map_or(Ok(()), TextOutline::check)
    }

    fn default_emissive() -> f32 {
        Self::DEFAULT_EMISSIVE
    }
}
