use crate::{BoneMask, Playback};

/// A named part of an animator that plays its own clips on its own bones.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationLayer {
    pub(crate) name: String,
    pub(crate) bones: Vec<String>,
    pub(crate) mask: BoneMask,
    pub(crate) weight: f32,
    pub playback: Playback,
}

impl AnimationLayer {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn bones(&self) -> &[String] {
        &self.bones
    }

    pub fn mask(&self) -> &BoneMask {
        &self.mask
    }

    /// From 0 to 1. Multiplies the weights of the clips of the layer.
    pub fn weight(&self) -> f32 {
        self.weight
    }
}
