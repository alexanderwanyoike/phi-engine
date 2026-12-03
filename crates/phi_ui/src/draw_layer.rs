use crate::{ElementId, UiShape, UiTextArea};

/// The shapes and the text of one layer, in the order to draw them. The text draws over the shapes.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawLayer {
    pub layer: ElementId,
    pub order: i32,
    pub shapes: Vec<UiShape>,
    pub texts: Vec<UiTextArea>,
}
