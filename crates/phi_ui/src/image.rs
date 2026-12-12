use phi_scene::TextureLink;

use crate::{UiColor, UiRect};

/// One image to draw in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiImage {
    pub source: TextureLink,
    pub rect: UiRect,
    pub tint: UiColor,
}
