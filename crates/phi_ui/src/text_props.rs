use crate::{TextSize, UiColor};

/// The properties of a text element. Layout gives it no size until text measuring is added.
#[derive(Debug, Clone, PartialEq)]
pub struct TextProps {
    pub content: String,
    pub size: TextSize,
    pub color: UiColor,
}
