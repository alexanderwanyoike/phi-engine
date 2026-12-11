use phi_core::{Color, Entity, Transform2D};
use phi_scene::{Image, ImageFilter, ImageRegion, Shape2D, TextureLink};

/// A visible 2D shape of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteDesc {
    /// The live entity, or None for a synthetic sprite.
    pub entity: Option<Entity>,
    pub transform: Transform2D,
    pub shape: Shape2D,
    pub color: Color,
    /// The multiplier of the colour. A value above 1 makes the shape glow.
    pub emissive: f32,
    pub image: Option<TextureLink>,
    pub region: Option<ImageRegion>,
    pub filter: ImageFilter,
    /// The bit of the sprite entity's view layer.
    pub layer_bit: u32,
}

impl SpriteDesc {
    /// The original pixel rectangle, including the full image when no region is set.
    pub fn pixel_region(&self, image: &Image) -> Option<ImageRegion> {
        let region = self.region.unwrap_or(ImageRegion {
            x: 0,
            y: 0,
            width: image.width(),
            height: image.height(),
        });
        region.fits(image.width(), image.height()).then_some(region)
    }
}
