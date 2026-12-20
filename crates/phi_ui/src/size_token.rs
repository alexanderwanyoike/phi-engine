use serde::{Deserialize, Serialize};

/// The height of a capital letter of body text in UI units, as Xbox Accessibility Guideline 101 requires.
const BODY_LETTER_HEIGHT: f32 = 18.0;

/// The text size tokens. There are no other sizes, so no text is smaller than `Body`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SizeToken {
    #[default]
    Body,
    Heading,
    Title,
}

impl SizeToken {
    /// The height of a capital letter in UI units.
    pub fn letter_height(self) -> f32 {
        let times_body = match self {
            Self::Body => 1.0,
            Self::Heading => 1.35,
            Self::Title => 1.8,
        };
        BODY_LETTER_HEIGHT * times_body
    }
}
