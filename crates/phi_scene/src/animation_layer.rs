use crate::{BoneMask, Playback};

/// A named part of an animator that plays its own clips on its own bones.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationLayer {
    pub(crate) name: String,
    pub(crate) bones: Vec<String>,
    pub(crate) mask: BoneMask,
    pub(crate) weight: f32,
    /// The weights at the last two fixed steps, for the pose between them.
    pub(crate) step_weights: [f32; 2],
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

    /// Keeps the weight of this fixed step for the render pose.
    pub(crate) fn record_step_weight(&mut self) {
        self.step_weights = [self.step_weights[1], self.weight];
    }

    /// The weight between the last two fixed steps, as the clip times and fades of the render
    /// pose are.
    pub fn render_weight(&self, fraction: f32) -> f32 {
        let [previous, current] = self.step_weights;
        previous + (current - previous) * fraction
    }
}
