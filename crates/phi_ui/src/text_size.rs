use serde::{Deserialize, Serialize};

use crate::SizeToken;

/// The largest letter height. It keeps each glyph image smaller than the atlas: the WebGL2 limits
/// of wgpu give textures of 2048 pixels, and at 4K with text scale 2 a letter height of 160 makes
/// capitals 640 pixels high, so one display glyph stays below about 1000 pixels.
const MAX_LETTER_HEIGHT: f32 = 160.0;

/// The size of a text: a token or the height of a capital letter in UI units, from 18 to 160.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "size needs body, heading, title or a letter height from 18 to 160 UI units, such as 24"
)]
pub enum TextSize {
    Token(SizeToken),
    /// A letter height in UI units, from 18 to 160.
    Height(f32),
}

impl TextSize {
    /// The height of a capital letter in UI units.
    pub fn letter_height(self) -> f32 {
        match self {
            Self::Token(token) => token.letter_height(),
            Self::Height(height) => height,
        }
    }

    /// Large text: a letter height from 24.3 UI units (`heading`). It is stricter than WCAG,
    /// which measures the font size and not the cap height.
    pub fn is_large(self) -> bool {
        self.letter_height() >= SizeToken::Heading.letter_height()
    }

    pub(crate) fn check(self) -> Result<(), &'static str> {
        let range = SizeToken::Body.letter_height()..=MAX_LETTER_HEIGHT;
        if range.contains(&self.letter_height()) {
            Ok(())
        } else {
            Err("size needs a letter height from 18 to 160 UI units, such as 24")
        }
    }
}

impl Default for TextSize {
    fn default() -> Self {
        Self::Token(SizeToken::default())
    }
}
