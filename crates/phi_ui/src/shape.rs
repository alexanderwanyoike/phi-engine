use crate::{ShapeKind, UiColor, UiRect};

/// One shape to draw, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiShape {
    pub kind: ShapeKind,
    pub rect: UiRect,
    pub color: UiColor,
    pub corner_radius: f32,
}
