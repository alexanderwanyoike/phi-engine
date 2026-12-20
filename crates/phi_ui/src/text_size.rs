use serde::{Deserialize, Serialize};

use crate::SizeToken;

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
}

impl Default for TextSize {
    fn default() -> Self {
        Self::Token(SizeToken::default())
    }
}
