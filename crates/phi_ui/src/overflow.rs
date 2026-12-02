use crate::{ElementId, UiRect};

/// An element that is not fully on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Overflow {
    pub element: ElementId,
    pub rect: UiRect,
}
