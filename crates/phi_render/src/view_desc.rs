use phi_core::Entity;
use phi_scene::{CameraClear, RenderTextureId, RenderTextureSize};

use crate::Camera3DDesc;

/// One active 3D texture view, after the extract step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDesc {
    pub entity: Entity,
    pub target: RenderTextureId,
    pub order: i32,
    pub camera: Camera3DDesc,
    pub clear: CameraClear,
}

/// A texture declared in the project. The renderer applies its size rule to the output size.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderTextureDesc {
    pub id: RenderTextureId,
    pub name: String,
    pub size: RenderTextureSize,
}

impl RenderTextureDesc {
    /// Gives the target dimensions for the current output size, with at least one pixel per axis.
    pub fn pixel_size(&self, output: (u32, u32)) -> (u32, u32) {
        match self.size {
            RenderTextureSize::Pixels(width, height) => (width, height),
            RenderTextureSize::Scale(scale) => {
                let scaled = |value| ((value as f32 * scale).round() as u32).max(1);
                (scaled(output.0), scaled(output.1))
            }
        }
    }
}
