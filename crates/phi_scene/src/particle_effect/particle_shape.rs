use serde::{Deserialize, Serialize};

use crate::Shape2D;

/// A built-in particle picture for an emitter with no image.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticleShape {
    Quad,
    #[default]
    Circle,
    Ring,
    Diamond,
    Triangle,
}

impl From<ParticleShape> for Shape2D {
    fn from(shape: ParticleShape) -> Self {
        match shape {
            ParticleShape::Quad => Self::Quad,
            ParticleShape::Circle => Self::Circle,
            ParticleShape::Ring => Self::Ring,
            ParticleShape::Diamond => Self::Diamond,
            ParticleShape::Triangle => Self::Triangle,
        }
    }
}
