use std::collections::BTreeSet;

use phi_asset::Handle;

use crate::{AnimationClip, ModelPath, PlayingClip};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub main: Option<PlayingClip>,
    pub(crate) warned_partial_bindings: BTreeSet<(Handle<AnimationClip>, String)>,
}

impl Animator {
    pub fn new(model: ModelPath) -> Self {
        Self {
            model,
            main: None,
            warned_partial_bindings: BTreeSet::new(),
        }
    }
}
