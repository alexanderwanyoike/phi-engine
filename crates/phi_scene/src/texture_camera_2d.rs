use phi_core::Color;
use serde::{Deserialize, Serialize};

use crate::texture_camera::{active, target_id, target_name};
use crate::{
    Camera2D, LayerMask, RenderTextureId, RenderTextures, TextureCameraError, ViewLayerNames,
    ViewLayerSelection,
};

/// A 2D view uses a file name or live target ID and the entity's world position.
/// Target, order and active follow Bevy 0.20.0 Camera (MIT or Apache 2.0). See THIRD_PARTY.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "T: Serialize, L: Serialize + Default + PartialEq",
        deserialize = "T: Deserialize<'de>, L: Deserialize<'de> + Default"
    )
)]
pub struct TextureCamera2DFields<T, L = LayerMask> {
    pub target: T,
    #[serde(default)]
    pub order: i32,
    #[serde(default = "active")]
    pub active: bool,
    #[serde(default = "half_height")]
    pub half_height: f32,
    #[serde(default = "clear_color")]
    pub clear_color: Color,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub layers: L,
}

/// Live 2D texture camera.
pub type TextureCamera2D = TextureCamera2DFields<RenderTextureId>;
/// 2D texture camera in a scene or prefab file.
pub type TextureCamera2DFile = TextureCamera2DFields<String, ViewLayerSelection>;

fn half_height() -> f32 {
    Camera2D::default().half_height
}

fn clear_color() -> Color {
    Camera2D::default().clear_color
}

impl<T, L> TextureCamera2DFields<T, L> {
    fn with_fields<U, M>(&self, target: U, layers: M) -> TextureCamera2DFields<U, M> {
        TextureCamera2DFields {
            target,
            order: self.order,
            active: self.active,
            half_height: self.half_height,
            clear_color: self.clear_color,
            layers,
        }
    }

    /// Checks the orthographic scale.
    ///
    /// # Errors
    /// Returns an error if the half-height is not finite and positive.
    pub fn validate_projection(&self) -> Result<(), TextureCameraError> {
        if !self.half_height.is_finite() || self.half_height <= 0.0 {
            return Err(TextureCameraError::HalfHeight(self.half_height));
        }
        Ok(())
    }
}

impl TextureCamera2D {
    /// Makes an active camera with the main 2D camera's default scale and clear colour.
    pub fn new(target: RenderTextureId) -> Self {
        Self {
            target,
            order: 0,
            active: true,
            half_height: half_height(),
            clear_color: clear_color(),
            layers: LayerMask::default(),
        }
    }

    /// Gives the camera fields with project names.
    /// # Errors
    /// Returns an error if the live target or a layer bit has no project name.
    pub fn to_file(
        self,
        textures: &RenderTextures,
        layers: &ViewLayerNames,
    ) -> Result<TextureCamera2DFile, TextureCameraError> {
        Ok(self.with_fields(
            target_name(self.target, textures)?,
            layers.selection(self.layers)?,
        ))
    }
}

impl TextureCamera2DFile {
    pub(crate) fn target_id(
        &self,
        textures: &RenderTextures,
    ) -> Result<RenderTextureId, TextureCameraError> {
        let id = target_id(&self.target, textures)?;
        self.validate_projection()?;
        Ok(id)
    }

    /// Checks the camera and finds its project-local target and layer mask.
    /// # Errors
    /// Returns an error for wrong camera values or unknown project names.
    pub fn resolve(
        &self,
        textures: &RenderTextures,
        layers: &ViewLayerNames,
    ) -> Result<TextureCamera2D, TextureCameraError> {
        Ok(self.with_fields(self.target_id(textures)?, layers.mask(&self.layers)?))
    }
}
