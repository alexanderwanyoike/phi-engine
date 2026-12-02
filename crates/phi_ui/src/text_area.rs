use crate::{ElementId, UiColor, UiRect};

/// One text element to draw, in physical pixels. `UiLayout::text` gives its shaped text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiTextArea {
    pub element: ElementId,
    pub rect: UiRect,
    pub color: UiColor,
}
