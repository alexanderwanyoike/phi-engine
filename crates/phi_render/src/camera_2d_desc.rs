use phi_core::{Color, Vec2};

/// The 2D view of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2DDesc {
    pub position: Vec2,
    /// Half the height of the visible world, in world units.
    pub half_height: f32,
    /// The background of a frame with no meshes.
    pub clear_color: Color,
    /// Draw the arena grid behind the sprites when the frame has no meshes.
    pub show_grid: bool,
}
