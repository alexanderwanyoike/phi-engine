use crate::PlayingClip;

/// A previously active clip whose weight falls in simulation seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct FadingClip {
    pub playing: PlayingClip,
    pub weight: f32,
    pub fall_per_second: f32,
    pub last_weight_step: f32,
    precise_weight: f64,
}

impl FadingClip {
    pub(crate) fn new(playing: PlayingClip, weight: f32, seconds: f32) -> Self {
        let fall_per_second = (1.0 / f64::from(seconds)).min(f64::from(f32::MAX)) as f32;
        Self {
            playing,
            weight,
            fall_per_second,
            last_weight_step: 0.0,
            precise_weight: f64::from(weight),
        }
    }

    pub fn advance_weight(&mut self, seconds: f32) {
        let old = self.weight;
        self.precise_weight =
            (self.precise_weight - f64::from(self.fall_per_second) * f64::from(seconds)).max(0.0);
        self.weight = self.precise_weight as f32;
        self.last_weight_step = old - self.weight;
    }

    /// Greedy layer weight, as in Bevy's AnimationTransitions: the newest outgoing
    /// clip takes its share of what the later layers have left.
    pub fn take_weight(&self, remaining: &mut f32, fraction: f32) -> f32 {
        let raw = self.weight + (1.0 - fraction) * self.last_weight_step;
        let weight = raw * *remaining;
        *remaining -= weight;
        weight
    }
}
