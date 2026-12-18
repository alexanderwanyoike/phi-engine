use serde::Deserialize;

use super::field_checks::{at_least, between, field, Checked};

/// `count` particles at `time` seconds after the emitter starts.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleBurst {
    pub time: f32,
    pub count: u32,
}

impl ParticleBurst {
    pub(crate) fn check(&self, path: &str, max: u32) -> Checked {
        at_least(&field(path, "time"), self.time, 0.0)?;
        between(&field(path, "count"), self.count, 1, max)
    }
}
