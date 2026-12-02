use crate::{TextSize, UiColor};

/// The properties of a text element. The layout gives it the size of its shaped text.
#[derive(Debug, Clone, PartialEq)]
pub struct TextProps {
    pub content: String,
    pub size: TextSize,
    pub color: UiColor,
}
