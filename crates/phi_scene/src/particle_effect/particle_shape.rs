use serde::Deserialize;

/// A built-in particle picture for an emitter with no image.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleShape {
    Quad,
    #[default]
    Circle,
    Ring,
    Diamond,
    Triangle,
}
