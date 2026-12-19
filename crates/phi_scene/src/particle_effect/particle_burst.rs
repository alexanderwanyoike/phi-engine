use serde::{Deserialize, Serialize};

use super::field_checks::{at_least, between, field, Checked};
use super::EffectFieldError;

/// `count` particles at `time` seconds after the emitter starts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleBurst {
    pub time: f32,
    pub count: u32,
}

impl ParticleBurst {
    /// A burst at or after the end of the duration never fires.
    pub(crate) fn check(&self, path: &str, max: u32, duration: Option<f32>) -> Checked {
        let time = field(path, "time");
        at_least(&time, self.time, 0.0)?;
        if let Some(duration) = duration.filter(|duration| self.time >= *duration) {
            return Err(EffectFieldError::new(
                time,
                format!(
                    "needs a value less than the duration, {duration}. It got {}.",
                    self.time
                ),
            ));
        }
        between(&field(path, "count"), self.count, 1, max)
    }
}
