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
