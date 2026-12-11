use std::collections::BTreeSet;

use phi_asset::Handle;

use crate::{AnimationClip, ModelPath, Playback};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub base: Playback,
    pub(crate) warned_partial_bindings: BTreeSet<(Handle<AnimationClip>, String)>,
}

impl Animator {
    pub fn new(model: ModelPath) -> Self {
        Self {
            model,
            base: Playback::default(),
            warned_partial_bindings: BTreeSet::new(),
        }
    }
}
