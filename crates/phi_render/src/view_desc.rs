use phi_core::Entity;
use phi_scene::{CameraClear, RenderTextureId, RenderTextureSize};

use crate::{Camera2DDesc, Camera3DDesc, CameraProjection, ClipProjectionError, ViewClipPlane};

/// One active texture view, after the extract step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDesc {
    pub entity: Entity,
    pub target: RenderTextureId,
    pub order: i32,
    pub camera: ViewCamera,
}

/// The draw type and camera data for one texture view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewCamera {
    TwoD(Camera2DDesc),
    ThreeD(TextureView3D),
}

impl ViewCamera {
    /// The clear of the view, the sky or a colour.
    pub fn clear(&self) -> CameraClear {
        match self {
            Self::TwoD(camera) => camera.clear,
            Self::ThreeD(camera) => camera.clear,
        }
    }
}

/// The perspective and clear settings of a 3D texture view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextureView3D {
    pub camera: Camera3DDesc,
    pub clear: CameraClear,
    pub clip_plane: Option<ViewClipPlane>,
}

impl TextureView3D {
    /// Calculates the perspective for the target, with the optional oblique near plane.
    ///
    /// # Errors
    /// Returns an error if the plane cannot make a finite projection inside the view.
    pub fn projection(&self, aspect: f32) -> Result<CameraProjection, ClipProjectionError> {
        let mut projection = self.camera.projection(aspect);
        if let Some(plane) = self.clip_plane {
            projection.projection = plane.apply(projection.projection)?;
        }
        Ok(projection)
    }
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
