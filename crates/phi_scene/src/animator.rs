use std::collections::BTreeSet;

use phi_asset::Handle;

use crate::{AnimationClip, FadingClip, ModelPath, PlayingClip};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub main: Option<PlayingClip>,
    pub fading: Vec<FadingClip>,
    /// The previous fixed step's outgoing layers, including those that reached zero.
    pub render_fading: Vec<FadingClip>,
    pub(crate) warned_partial_bindings: BTreeSet<(Handle<AnimationClip>, String)>,
}

impl Animator {
    pub fn new(model: ModelPath) -> Self {
        Self {
            model,
            main: None,
            fading: Vec::new(),
            render_fading: Vec::new(),
            warned_partial_bindings: BTreeSet::new(),
        }
    }

    pub(crate) fn begin_transition(
        &mut self,
        old: Option<PlayingClip>,
        incoming: &PlayingClip,
        seconds: f32,
    ) {
        if seconds == 0.0 {
            self.fading.clear();
            self.render_fading.clear();
            return;
        }

        // Bevy AnimationTransitions::play starts the old main at its effective weight.
        let mut remaining = 1.0;
        for fade in self.fading.iter().rev() {
            fade.take_weight(&mut remaining, 1.0);
        }
        self.fading.retain(|fade| {
            fade.playing.clip != incoming.clip || fade.playing.name != incoming.name
        });
        if let Some(old) = old.filter(|_| remaining > 0.0) {
            self.fading.push(FadingClip::new(old, remaining, seconds));
        }
        for fade in &mut self.fading {
            fade.playing.last_step = 0.0;
            fade.last_weight_step = 0.0;
        }
        self.render_fading.clone_from(&self.fading);
    }
}
