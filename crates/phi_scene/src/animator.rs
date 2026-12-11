use std::collections::BTreeSet;

use phi_asset::Handle;

use crate::{AnimationClip, FadingClip, ModelPath, PlayingClip};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub main: Option<PlayingClip>,
    fading: Vec<FadingClip>,
    /// The previous fixed step's outgoing layers, including those that reached zero.
    render_fading: Vec<FadingClip>,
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

    pub fn fading(&self) -> &[FadingClip] {
        &self.fading
    }

    pub fn render_fading(&self) -> &[FadingClip] {
        &self.render_fading
    }

    /// Advances the outgoing layers and records the complete last step for rendering.
    /// The caller advances each outgoing clip's clock using its current asset length.
    pub fn advance_fades(&mut self, dt: f32, mut advance_clip: impl FnMut(&mut PlayingClip)) {
        for fade in &mut self.fading {
            advance_clip(&mut fade.playing);
            fade.advance_weight(dt);
        }
        // Render interpolation still needs the layers that reached zero in this step.
        self.render_fading.clone_from(&self.fading);
        self.fading.retain(|fade| fade.weight() > 0.0);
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
        let matches_incoming =
            |playing: &PlayingClip| playing.clip == incoming.clip && playing.name == incoming.name;
        let replay = old.as_ref().is_some_and(matches_incoming);
        let mut remaining = 1.0;
        let mut replay_weight = 0.0;
        for fade in self.fading.iter().rev() {
            let weight = fade.take_weight(&mut remaining, 1.0);
            // Finished replays share the end pose. Do not drop its previous weight.
            if replay && matches_incoming(&fade.playing) {
                replay_weight += weight;
            }
        }
        self.fading.retain(|fade| !matches_incoming(&fade.playing));
        let weight = (remaining + replay_weight).min(1.0);
        if let Some(old) = old.filter(|_| weight > 0.0) {
            self.fading.push(FadingClip::new(old, weight, seconds));
        }
        for fade in &mut self.fading {
            fade.reset_weight_history();
        }
        self.render_fading.clone_from(&self.fading);
    }
}
