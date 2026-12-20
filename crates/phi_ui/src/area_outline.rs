use crate::UiColor;

/// The outline of a text area. The width is in physical pixels outside the letters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaOutline {
    pub width: f32,
    pub color: UiColor,
}
