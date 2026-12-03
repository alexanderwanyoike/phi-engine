/// The forms that the interface pass can draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShapeKind {
    Rect,
    /// The edge of a rounded rectangle, inside its rect, `width` physical pixels wide.
    Outline {
        width: f32,
    },
    Circle,
    Diamond,
    Triangle,
    Check,
    /// A triangle that points left, as on the left of a choice.
    ArrowLeft,
    ArrowRight,
}
