use serde::Deserialize;

/// `count` particles at `time` seconds after the emitter starts.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleBurst {
    pub time: f32,
    pub count: u32,
}
