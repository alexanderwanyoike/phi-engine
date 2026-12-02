use crate::{ElementId, UiShape};

/// The shapes of one layer, in the order to draw them.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawLayer {
    pub layer: ElementId,
    pub order: i32,
    pub shapes: Vec<UiShape>,
}
