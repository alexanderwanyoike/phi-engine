use phi_core::Vec2;
use phi_scene::{CameraClear, LayerMask};

/// The 2D view of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2DDesc {
    pub position: Vec2,
    /// Half the height of the visible world, in world units.
    pub half_height: f32,
    /// The background of a frame with no meshes.
    pub clear: CameraClear,
    pub layer_mask: LayerMask,
}

impl Camera2DDesc {
    /// The half height that the main 2D view draws, at least the smallest half height of a camera
    /// command.
    pub fn drawn_half_height(&self) -> f32 {
        self.half_height
            .max(phi_scene::CAMERA_LIMITS.min_half_height)
    }
}
