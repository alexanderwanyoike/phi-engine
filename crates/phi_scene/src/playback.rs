use crate::{FadingClip, PlayingClip};

/// The main clip and the outgoing clips of one part of an animator.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playback {
    pub main: Option<PlayingClip>,
    fading: Vec<FadingClip>,
    /// The previous fixed step's outgoing clips, including those that reached zero.
    render_fading: Vec<FadingClip>,
}

impl Playback {
    /// True while a clip plays or fades out.
    pub fn is_active(&self) -> bool {
        self.main.is_some() || !self.fading.is_empty()
    }

    pub fn fading(&self) -> &[FadingClip] {
        &self.fading
    }

    pub fn render_fading(&self) -> &[FadingClip] {
        &self.render_fading
    }

    /// Advances the outgoing clips and records the complete last step for rendering.
    /// The caller advances each outgoing clip's clock using its current asset length.
    pub fn advance_fades(&mut self, dt: f32, mut advance_clip: impl FnMut(&mut PlayingClip)) {
        for fade in &mut self.fading {
            advance_clip(&mut fade.playing);
            fade.advance_weight(dt);
        }
        // Render interpolation still needs the clips that reached zero in this step.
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
            fade.reset_weight_history();
        }
        self.render_fading.clone_from(&self.fading);
    }
}
