use crate::{ElementId, UiGraphic, UiShape, UiTextArea};

/// The graphics and text of one layer, in draw order. Text draws over the graphics.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawLayer {
    pub layer: ElementId,
    pub order: i32,
    /// The renderers draw the layer into the scene before bloom.
    pub bloom: bool,
    pub graphics: Vec<UiGraphic>,
    pub texts: Vec<UiTextArea>,
}

impl DrawLayer {
    pub fn shapes(&self) -> impl Iterator<Item = &UiShape> {
        self.graphics.iter().filter_map(|graphic| match graphic {
            UiGraphic::Shape(shape) => Some(shape),
            UiGraphic::Image(_) => None,
        })
    }

    pub(crate) fn push_shape(&mut self, shape: UiShape) {
        self.graphics.push(shape.into());
    }
}
