use crate::PlayingClip;

/// A previously active clip whose weight falls in simulation seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct FadingClip {
    /// `None` is nothing, the pose below a layer: a layer fades in from it at its first clip.
    pub playing: Option<PlayingClip>,
    last_weight_step: f32,
    fall_per_second: f64,
    seconds_left: f64,
}

impl FadingClip {
    pub(crate) fn new(playing: Option<PlayingClip>, weight: f32, seconds: f32) -> Self {
        let duration = f64::from(seconds);
        Self {
            playing,
            fall_per_second: duration.recip(),
            last_weight_step: 0.0,
            seconds_left: f64::from(weight) * duration,
        }
    }

    pub fn weight(&self) -> f32 {
        (self.seconds_left * self.fall_per_second).clamp(0.0, 1.0) as f32
    }

    pub(crate) fn advance_weight(&mut self, seconds: f32) {
        let old = self.weight();
        // Count down duration, not a rounded weight, so a one-step fade expires exactly.
        self.seconds_left = (self.seconds_left - f64::from(seconds)).max(0.0);
        self.last_weight_step = old - self.weight();
    }

    pub(crate) fn reset_weight_history(&mut self) {
        self.last_weight_step = 0.0;
    }

    /// Greedy clip weight, as in Bevy's AnimationTransitions: the newest outgoing
    /// clip takes its weighted share first, before the older outgoing clips.
    pub fn take_weight(&self, remaining: &mut f32, fraction: f32) -> f32 {
        let raw = (self.weight() + (1.0 - fraction) * self.last_weight_step).clamp(0.0, 1.0);
        let weight = raw * *remaining;
        *remaining -= weight;
        weight
    }
}
