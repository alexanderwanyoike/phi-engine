use crate::{ImageFilter, Shape2D, TextureLink};

/// What each particle of a draw shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticleLook {
    Shape(Shape2D),
    Image(TextureLink, ImageFilter),
}
