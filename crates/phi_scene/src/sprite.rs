use std::convert::Infallible;

use phi_asset::AssetServer;
use phi_core::{Color, World};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    Image, ImagePath, RenderTextures, SceneError, Shape2D, SpriteAssetError, TextureFileLink,
    TextureLink,
};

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
    pub(crate) fn check_bounds(self, path: &str, image: &Image) -> Result<(), SpriteAssetError> {
        if !self.fits(image.width(), image.height()) {
            return Err(SpriteAssetError::RegionOutsideImage {
                path: path.to_owned(),
                width: image.width(),
                height: image.height(),
            });
        }
        Ok(())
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
    /// The half size of the shape at a scale of 1. A sprite with an image does not use it.
    #[serde(
        default = "default_shape_half_size",
        skip_serializing_if = "is_default_shape_half_size"
    )]
    pub shape_half_size: f32,
}

fn default_shape_half_size() -> f32 {
    1.0
}

fn is_default_shape_half_size(half_size: &f32) -> bool {
    *half_size == default_shape_half_size()
}

/// A live sprite uses an image handle or render texture ID from the same world.
pub type Sprite2D = Sprite<TextureLink>;
/// A file sprite uses an image file path or project render texture name.
pub type SpriteFile = Sprite<TextureFileLink<ImagePath>>;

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
            shape_half_size: default_shape_half_size(),
        }
    }
}

impl<I> Sprite<I> {
    fn validate_fields(&self, render_link: bool) -> Result<(), SpriteAssetError> {
        if !self.shape_half_size.is_finite() || self.shape_half_size <= 0.0 {
            return Err(SpriteAssetError::ShapeHalfSize(self.shape_half_size));
        }
        if self.image.is_some() && self.shape != Shape2D::Quad {
            return Err(SpriteAssetError::ImageShape);
        }
        if let Some(region) = self.region {
            if self.image.is_none() {
                return Err(SpriteAssetError::RegionWithoutImage);
            }
            if render_link {
                return Err(SpriteAssetError::RenderTextureRegion);
            }
            if region.width == 0 || region.height == 0 {
                return Err(SpriteAssetError::EmptyRegion);
            }
        }
        Ok(())
    }

    pub(crate) fn map_image<J>(self, map: impl FnOnce(I) -> J) -> Sprite<J> {
        self.try_map_image(|image| Ok::<_, Infallible>(map(image)))
            .unwrap_or_else(|never| match never {})
    }

    fn try_map_image<J, E>(self, map: impl FnOnce(I) -> Result<J, E>) -> Result<Sprite<J>, E> {
        Ok(Sprite {
            color: self.color,
            emissive: self.emissive,
            shape: self.shape,
            visible: self.visible,
            image: self.image.map(map).transpose()?,
            region: self.region,
            filter: self.filter,
            shape_half_size: self.shape_half_size,
        })
    }
}

impl Sprite2D {
    pub fn validate(&self) -> Result<(), SpriteAssetError> {
        self.validate_fields(matches!(self.image, Some(TextureLink::Render(_))))
    }

    pub fn new(color: Color, emissive: f32, shape: Shape2D) -> Self {
        Self {
            color,
            emissive,
            shape,
            ..Default::default()
        }
    }

    /// Gives the file links of a runtime sprite.
    ///
    /// # Errors
    /// Returns an error if the link has no valid name in this world.
    pub fn to_file(self, world: &World) -> Result<SpriteFile, SceneError> {
        self.try_map_image(|link| {
            TextureFileLink::from_runtime(
                link,
                world.get_resource::<AssetServer>(),
                world
                    .get_resource::<RenderTextures>()
                    .unwrap_or(&RenderTextures::default()),
            )
        })
    }
}

impl SpriteFile {
    pub fn validate(&self) -> Result<(), SpriteAssetError> {
        self.validate_fields(matches!(self.image, Some(TextureFileLink::Render(_))))
    }

    /// Starts a free load if necessary. A new region needs decoded image dimensions.
    /// Keeps the old region of an existing sprite when its image is unavailable.
    pub fn load(
        self,
        world: &mut World,
        previous: Option<Sprite2D>,
    ) -> Result<Sprite2D, SpriteAssetError> {
        self.validate()?;
        let region = self.region;
        self.try_map_image(|link| {
            let loaded = link.load(world)?;
            if let (TextureFileLink::Image(path), TextureLink::Image(handle), Some(region)) =
                (&link, loaded, region)
            {
                let server = world.resource_or_default::<AssetServer>();
                let path = path.asset_path().to_string();
                if let Some(image) = server.assets::<Image>().get(handle) {
                    region.check_bounds(&path, image)?;
                } else if !previous.is_some_and(|sprite| {
                    sprite.image == Some(loaded) && sprite.region == Some(region)
                }) {
                    return Err(SpriteAssetError::NotReady(path));
                }
            }
            Ok(loaded)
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
