use phi_core::{Color, World};
use phi_scene::{
    ImageFilter, ImagePath, ImageRegion, SceneError, Shape2D, Sprite2D, SpriteAssetError,
    SpriteFile,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::wire_texture_link::WireTextureLink;

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WireImageRegion {
    Valid(ImageRegion),
    Invalid(Value),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireSprite2D {
    pub color: [f32; 4],
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
    #[serde(default)]
    pub image: Option<WireTextureLink>,
    #[serde(default)]
    pub region: Option<WireImageRegion>,
    #[serde(default)]
    pub filter: ImageFilter,
    #[serde(rename = "shapeHalfSize", default = "default_shape_half_size")]
    pub shape_half_size: f32,
}

fn default_shape_half_size() -> f32 {
    SpriteFile::default().shape_half_size
}

impl WireSprite2D {
    pub fn from_world(sprite: Sprite2D, world: &World) -> Result<Self, SceneError> {
        Ok(Self::from_file(sprite.to_file(world)?))
    }

    pub(crate) fn from_file(file: SpriteFile) -> Self {
        Self {
            color: file.color.to_array(),
            emissive: file.emissive,
            shape: file.shape,
            visible: file.visible,
            image: file.image.map(WireTextureLink::from_file),
            region: file.region.map(WireImageRegion::Valid),
            filter: file.filter,
            shape_half_size: file.shape_half_size,
        }
    }

    pub(crate) fn into_file(self) -> Result<SpriteFile, SpriteAssetError> {
        let image = self
            .image
            .map(WireTextureLink::into_file::<ImagePath>)
            .transpose()?;
        let region = self
            .region
            .map(|region| match region {
                WireImageRegion::Valid(region) => Ok(region),
                WireImageRegion::Invalid(value) => {
                    Err(SpriteAssetError::InvalidRegion(value.to_string()))
                }
            })
            .transpose()?;
        Ok(SpriteFile {
            color: Color::rgba(self.color[0], self.color[1], self.color[2], self.color[3]),
            emissive: self.emissive,
            shape: self.shape,
            visible: self.visible,
            image,
            region,
            filter: self.filter,
            shape_half_size: self.shape_half_size,
        })
    }
}
