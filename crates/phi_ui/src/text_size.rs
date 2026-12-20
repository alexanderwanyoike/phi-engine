use serde::{Deserialize, Serialize};

use crate::SizeToken;

/// The largest letter height. It keeps glyph images in the glyph atlas: the WebGL2 limits of wgpu
/// give textures of 2048 pixels, and at 4K with text scale 2 a letter height of 160 makes
/// capitals 640 pixels high, so the largest glyphs of a display font stay below about 1000.
const MAX_LETTER_HEIGHT: f32 = 160.0;

/// The letter height of `heading`, as a literal, because 18 * 1.35 in f32 is a little above 24.3.
const LARGE_LETTER_HEIGHT: f32 = 24.3;

/// The size of a text: a token or the height of a capital letter in UI units, from 18 to 160.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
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

    /// Large text in WCAG terms: a letter height of 24.3 UI units (`heading`) or more.
    pub fn is_large(self) -> bool {
        self.letter_height() >= LARGE_LETTER_HEIGHT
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
