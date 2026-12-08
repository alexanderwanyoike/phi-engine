use phi_asset::{AssetServer, Handle};
use phi_core::{Color, World};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{Image, ImagePath, Shape2D, SpriteAssetError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl ImageRegion {
    pub fn fits(self, width: u32, height: u32) -> bool {
        self.width > 0
            && self.height > 0
            && self
                .x
                .checked_add(self.width)
                .is_some_and(|right| right <= width)
            && self
                .y
                .checked_add(self.height)
                .is_some_and(|bottom| bottom <= height)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageFilter {
    #[default]
    Smooth,
    Pixelated,
}

impl ImageFilter {
    fn is_smooth(&self) -> bool {
        *self == Self::Smooth
    }
}

/// A sprite uses a typed handle at runtime and a project path in a file.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, bound(deserialize = "I: Deserialize<'de>"))]
pub struct Sprite<I> {
    pub color: Color,
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<I>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<ImageRegion>,
    #[serde(default, skip_serializing_if = "ImageFilter::is_smooth")]
    pub filter: ImageFilter,
}

/// Runtime sprite. When set directly by a Rust plugin, `image` must be a handle
/// to a PNG or JPEG path in the same world's asset server, without a label.
/// The scene export relies on this invariant.
pub type Sprite2D = Sprite<Handle<Image>>;
pub type SpriteFile = Sprite<ImagePath>;

impl<I> Default for Sprite<I> {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            emissive: 1.0,
            shape: Shape2D::Quad,
            visible: true,
            image: None,
            region: None,
            filter: ImageFilter::Smooth,
        }
    }
}

impl<I> Sprite<I> {
    pub fn validate(&self) -> Result<(), SpriteAssetError> {
        if self.image.is_some() && self.shape != Shape2D::Quad {
            return Err(SpriteAssetError::ImageShape);
        }
        if let Some(region) = self.region {
            if self.image.is_none() {
                return Err(SpriteAssetError::RegionWithoutImage);
            }
            if region.width == 0 || region.height == 0 {
                return Err(SpriteAssetError::EmptyRegion);
            }
        }
        Ok(())
    }

    pub(crate) fn map_image<J>(self, map: impl FnOnce(I) -> J) -> Sprite<J> {
        Sprite {
            color: self.color,
            emissive: self.emissive,
            shape: self.shape,
            visible: self.visible,
            image: self.image.map(map),
            region: self.region,
            filter: self.filter,
        }
    }
}

impl Sprite2D {
    pub fn neon(color: Color, emissive: f32, shape: Shape2D) -> Self {
        Self {
            color,
            emissive,
            shape,
            ..Default::default()
        }
    }

    pub(crate) fn to_file(self, world: &World) -> SpriteFile {
        self.map_image(|handle| {
            let path = world
                .get_resource::<AssetServer>()
                .and_then(|server| server.path(handle))
                .expect("a sprite image handle belongs to the world asset server");
            ImagePath::new(&path.to_string()).expect("a sprite image names an image file")
        })
    }
}

pub(crate) fn read_sprite_file<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<SpriteFile>, D::Error> {
    let sprite = Option::<SpriteFile>::deserialize(deserializer)?;
    if let Some(sprite) = &sprite {
        sprite.validate().map_err(serde::de::Error::custom)?;
    }
    Ok(sprite)
}
