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

    /// The camera that the main 2D view draws, with the drawn half height.
    pub fn drawn(&self) -> Self {
        Self {
            half_height: self.drawn_half_height(),
            ..*self
        }
    }

    /// Half the width and half the height of the visible world, for a target of `size` pixels.
    pub fn half_size(&self, size: (u32, u32)) -> Vec2 {
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        Vec2::new(self.half_height * aspect, self.half_height)
    }
}
