use crate::fade::Fade;
use crate::FadeSeconds;

/// A volume that can fade on the frame clock.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Level {
    /// The volume at the end of the fade.
    target: f32,
    fade: Option<Fade>,
}

impl Level {
    pub(crate) fn new(value: f32) -> Self {
        Self {
            target: value,
            fade: None,
        }
    }

    pub(crate) fn value(&self) -> f32 {
        self.fade.as_ref().map_or(self.target, Fade::value)
    }

    /// A new fade starts from the current value, and a fade of 0 seconds ends the fade.
    pub(crate) fn fade_to(&mut self, value: f32, seconds: FadeSeconds) {
        self.fade = (seconds.get() > 0.0).then(|| Fade::new(self.value(), value, seconds.get()));
        self.target = value;
    }

    pub(crate) fn advance(&mut self, delta: f32) {
        if let Some(fade) = &mut self.fade {
            fade.advance(delta);
            if fade.is_done() {
                self.fade = None;
            }
        }
    }

    /// The volume at the end of the fade, or the current volume when there is no fade.
    pub(crate) fn target(&self) -> f32 {
        self.target
    }

    pub(crate) fn seconds_left(&self) -> Option<f32> {
        self.fade.as_ref().map(Fade::seconds_left)
    }

    pub(crate) fn is_fading(&self) -> bool {
        self.fade.is_some()
    }
}
