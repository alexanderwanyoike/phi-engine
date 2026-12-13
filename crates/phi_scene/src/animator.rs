use std::collections::BTreeSet;

use phi_asset::Handle;

use crate::{AnimationClip, AnimationLayer, ModelPath, Playback};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub base: Playback,
    /// The last layer is on top.
    pub(crate) layers: Vec<AnimationLayer>,
    pub(crate) warned_partial_bindings: BTreeSet<(Handle<AnimationClip>, String)>,
}

impl Animator {
    pub fn new(model: ModelPath) -> Self {
        Self {
            model,
            base: Playback::default(),
            layers: Vec::new(),
            warned_partial_bindings: BTreeSet::new(),
        }
    }

    pub fn layers(&self) -> &[AnimationLayer] {
        &self.layers
    }

    /// The base, then each layer from the bottom to the top.
    pub fn playbacks_mut(&mut self) -> impl Iterator<Item = &mut Playback> {
        std::iter::once(&mut self.base)
            .chain(self.layers.iter_mut().map(|layer| &mut layer.playback))
    }

    /// Called after a fixed step writes its poses.
    pub fn end_fixed_step(&mut self) {
        for layer in &mut self.layers {
            layer.record_step_weight();
            layer.playback.clear_ended();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.base.is_active() || self.layers.iter().any(|layer| layer.playback.is_active())
    }
}
