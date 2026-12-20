use std::convert::Infallible;

use crate::{FadingClip, PlayingClip};

/// The main clip and the outgoing clips of one part of an animator.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playback {
    pub main: Option<PlayingClip>,
    fading: Vec<FadingClip>,
    /// The previous fixed step's outgoing clips, including those that reached zero.
    render_fading: Vec<FadingClip>,
    /// A layer fades in from nothing and out to nothing. The base starts its first clip at
    /// full weight, as before layers.
    fades_with_nothing: bool,
    /// The layer stopped since the last fixed step. Its bones take the pose below one more time,
    /// so a model with no base clip does not keep the last pose of the layer.
    ended: bool,
}

impl Playback {
    pub(crate) fn layer() -> Self {
        Self {
            fades_with_nothing: true,
            ..Self::default()
        }
    }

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

    /// The outgoing clips of the fixed step pose (`None`) or of a render pose.
    pub fn fades(&self, fraction: Option<f32>) -> &[FadingClip] {
        if fraction.is_some() {
            &self.render_fading
        } else {
            &self.fading
        }
    }

    pub fn has_ended(&self) -> bool {
        self.ended
    }

    pub(crate) fn clear_ended(&mut self) {
        self.ended = false;
    }

    /// Advances the outgoing clips and records the complete last step for rendering.
    /// The caller advances each outgoing clip's clock using its current asset length.
    pub fn advance_fades(&mut self, dt: f32, mut advance_clip: impl FnMut(&mut PlayingClip)) {
        for fade in &mut self.fading {
            if let Some(playing) = &mut fade.playing {
                advance_clip(playing);
            }
            fade.advance_weight(dt);
        }
        // Render interpolation still needs the clips that reached zero in this step.
        self.render_fading.clone_from(&self.fading);
        self.fading.retain(|fade| fade.weight() > 0.0);
        if self.main.is_none() && self.fading.is_empty() && !self.render_fading.is_empty() {
            self.ended = true;
        }
    }

    /// Gives each outgoing clip its greedy share, newest first, and returns the share left for
    /// the main clip. `lookup` finds the loaded clip of an outgoing clip, and a clip that is not
    /// loaded takes no share. `fraction` is `None` for the pose of the fixed step, or the part
    /// of the next step for a render pose.
    pub fn try_fade_shares<'a, T, E>(
        &'a self,
        fraction: Option<f32>,
        lookup: impl Fn(&'a PlayingClip) -> Option<T>,
        mut each: impl FnMut(Option<(&'a PlayingClip, T)>, f32) -> Result<(), E>,
    ) -> Result<f32, E> {
        let mut remaining = 1.0;
        for fade in self.fades(fraction).iter().rev() {
            let clip = match &fade.playing {
                Some(playing) => match lookup(playing) {
                    Some(clip) => Some((playing, clip)),
                    None => continue,
                },
                None => None,
            };
            let share = fade.take_weight(&mut remaining, fraction.unwrap_or(1.0));
            each(clip, share)?;
        }
        Ok(remaining)
    }

    /// The weight of the main clip, with the inputs of `try_fade_shares`.
    pub fn main_weight<'a, T>(
        &'a self,
        lookup: impl Fn(&'a PlayingClip) -> Option<T>,
        fraction: Option<f32>,
    ) -> f32 {
        let weight = self.try_fade_shares(fraction, lookup, |_, _| Ok::<_, Infallible>(()));
        match weight {
            Ok(weight) => weight,
            Err(never) => match never {},
        }
    }

    /// Fades the main clip out to nothing, the pose below the layer.
    pub(crate) fn stop(&mut self, seconds: f32) {
        if seconds == 0.0 && self.is_active() {
            self.ended = true;
        }
        match self.main.take() {
            Some(old) => self.begin_transition(Some(old), None, seconds),
            None if seconds == 0.0 => self.clear_fades(),
            None => {}
        }
    }

    /// `incoming` is `None` for a stop.
    pub(crate) fn begin_transition(
        &mut self,
        old: Option<PlayingClip>,
        incoming: Option<&PlayingClip>,
        seconds: f32,
    ) {
        if seconds == 0.0 {
            self.clear_fades();
            return;
        }

        // Bevy AnimationTransitions::play starts the old main at its effective weight.
        let matches_incoming = |playing: &Option<PlayingClip>| match (playing, incoming) {
            (Some(playing), Some(incoming)) => {
                playing.clip == incoming.clip && playing.name == incoming.name
            }
            (None, None) => true,
            _ => false,
        };
        let replay = incoming.is_some() && matches_incoming(&old);
        let mut remaining = 1.0;
        let mut replay_weight = 0.0;
        for fade in self.fading.iter().rev() {
            let weight = fade.take_weight(&mut remaining, 1.0);
            // Finished replays share the end pose. Keep its previous weight.
            if replay && matches_incoming(&fade.playing) {
                replay_weight += weight;
            }
        }
        self.fading.retain(|fade| !matches_incoming(&fade.playing));
        let weight = (remaining + replay_weight).min(1.0);
        let outgoing = match old {
            Some(old) => Some(Some(old)),
            None if self.fades_with_nothing => Some(None),
            None => None,
        };
        if let Some(outgoing) = outgoing.filter(|_| weight > 0.0) {
            self.fading.push(FadingClip::new(outgoing, weight, seconds));
        }
        for fade in &mut self.fading {
            fade.reset_weight_history();
        }
        self.render_fading.clone_from(&self.fading);
    }

    fn clear_fades(&mut self) {
        self.fading.clear();
        self.render_fading.clear();
    }
}

#[cfg(test)]
mod tests {
    use phi_asset::AssetServer;

    use super::*;
    use crate::ModelPath;

    fn playing(server: &mut AssetServer, index: u32) -> PlayingClip {
        PlayingClip {
            clip: server
                .load(&format!("assets/models/fighter.glb#Animation{index}"))
                .unwrap(),
            name: format!("clip{index}"),
            file: ModelPath::new("assets/models/fighter.glb").unwrap(),
            time: 0.0,
            speed: 1.0,
            looped: true,
            last_step: 0.0,
            bound_version: 0,
            bound_targets: Vec::new(),
        }
    }

    /// The weight loop of `sample_playback` before `main_weight`.
    fn old_main_weight(
        playback: &Playback,
        loaded: impl Fn(&PlayingClip) -> bool,
        fraction: Option<f32>,
    ) -> f32 {
        let fades = if fraction.is_some() {
            playback.render_fading()
        } else {
            playback.fading()
        };
        let mut remaining = 1.0;
        for fade in fades.iter().rev() {
            if fade
                .playing
                .as_ref()
                .is_some_and(|playing| !loaded(playing))
            {
                continue;
            }
            fade.take_weight(&mut remaining, fraction.unwrap_or(1.0));
        }
        remaining
    }

    fn play(playback: &mut Playback, next: PlayingClip, seconds: f32) {
        let old = playback.main.take();
        playback.begin_transition(old, Some(&next), seconds);
        playback.main = Some(next);
    }

    #[test]
    fn main_weight_gives_the_weights_of_the_old_sample_loop() {
        let mut server = AssetServer::default();
        let clips: Vec<_> = (0..3).map(|index| playing(&mut server, index)).collect();
        let mut faded = false;
        for mut playback in [Playback::default(), Playback::layer()] {
            play(&mut playback, clips[0].clone(), 0.5);
            playback.advance_fades(0.125, |_| {});
            play(&mut playback, clips[1].clone(), 0.5);
            playback.advance_fades(0.125, |_| {});
            play(&mut playback, clips[2].clone(), 0.25);
            playback.advance_fades(0.125, |_| {});
            for unloaded in [None, Some(&clips[0]), Some(&clips[1])] {
                let loaded = |playing: &PlayingClip| Some(playing) != unloaded;
                for fraction in [None, Some(0.0), Some(0.5), Some(1.0)] {
                    let old = old_main_weight(&playback, loaded, fraction);
                    let new =
                        playback.main_weight(|playing| loaded(playing).then_some(()), fraction);
                    assert_eq!(new, old, "{unloaded:?} at {fraction:?}");
                    faded |= old > 0.0 && old < 1.0;
                }
            }
        }
        assert!(
            faded,
            "the test must cover a main clip that has part of the weight"
        );
    }
}
