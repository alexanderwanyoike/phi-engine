use crate::{UiImage, UiShape};

/// A graphic of one interface layer, in draw order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiGraphic {
    Shape(UiShape),
    Image(UiImage),
}

impl From<UiShape> for UiGraphic {
    fn from(shape: UiShape) -> Self {
        Self::Shape(shape)
    }
}
