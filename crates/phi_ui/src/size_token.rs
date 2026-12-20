use serde::{Deserialize, Serialize};

/// The text size tokens, from `Body`, the smallest text size, up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SizeToken {
    #[default]
    Body,
    Heading,
    Title,
}

impl SizeToken {
    /// The height of a capital letter in UI units. Body text is 18, as Xbox Accessibility
    /// Guideline 101 requires, and the steps are 1.35 and 1.8 times body. The heights are
    /// literals, because 18 * 1.35 in f32 is a little above 24.3, the edge of large text.
    pub fn letter_height(self) -> f32 {
        match self {
            Self::Body => 18.0,
            Self::Heading => 24.3,
            Self::Title => 32.4,
        }
    }
}
