use phi_scene::TextureLink;
use serde::{Deserialize, Serialize};

use crate::UiColor;

/// An image in a box with a tint. The size is in UI units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageProps<L = TextureLink> {
    pub source: L,
    pub width: f32,
    pub height: f32,
    pub tint: UiColor,
}

impl<L> ImageProps<L> {
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        if !self.width.is_finite()
            || self.width <= 0.0
            || !self.height.is_finite()
            || self.height <= 0.0
        {
            return Err("image width and height must be finite and positive");
        }
        if !<[f32; 4]>::from(self.tint).into_iter().all(f32::is_finite) {
            return Err("image tint must be finite");
        }
        Ok(())
    }

    pub(crate) fn try_map_source<M, E>(
        self,
        map: impl FnOnce(L) -> Result<M, E>,
    ) -> Result<ImageProps<M>, E> {
        Ok(ImageProps {
            source: map(self.source)?,
            width: self.width,
            height: self.height,
            tint: self.tint,
        })
    }
}
