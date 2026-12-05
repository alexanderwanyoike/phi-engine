use phi_core::{Color, Transform2D};
use phi_scene::Shape2D;

/// A visible 2D shape of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteDesc {
    pub transform: Transform2D,
    pub shape: Shape2D,
    pub color: Color,
    /// The multiplier of the colour. A value above 1 makes the shape glow.
    pub emissive: f32,
}
