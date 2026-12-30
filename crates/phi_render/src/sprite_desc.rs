use phi_core::{Color, Entity, Transform2D, Vec2};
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
    /// The half size of a shape with no image at a scale of 1.
    pub shape_half_size: f32,
    /// The bit of the sprite entity's view layer.
    pub layer_bit: u32,
}

/// The part of the quad from -1 to 1 that the shapes fill. The rest of the quad holds the glow.
const SHAPE_FILL: f32 = 0.82;

impl SpriteDesc {
    /// The half size of the quad in world units at each axis. A shape with no image gets a
    /// larger quad, so that the shape fills `shape_half_size` and its glow has the margin.
    pub fn quad_scale(&self) -> Vec2 {
        match self.image {
            None => self.transform.scale * (self.shape_half_size / SHAPE_FILL),
            Some(_) => self.transform.scale,
        }
    }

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
