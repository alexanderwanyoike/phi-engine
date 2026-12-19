use serde::{Deserialize, Serialize};

use super::field_checks::Checked;
use super::EffectFieldError;

/// A value that each particle picks at random from `min` to `max`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "RangeForm", into = "RangeForm")]
pub struct ParticleRange {
    pub min: f32,
    pub max: f32,
}

impl ParticleRange {
    pub const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }

    pub const fn constant(value: f32) -> Self {
        Self::new(value, value)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "needs a number or [min, max], such as [1.5, 2.5]."
)]
enum RangeForm {
    One(f32),
    Two(f32, f32),
}

impl From<RangeForm> for ParticleRange {
    fn from(form: RangeForm) -> Self {
        match form {
            RangeForm::One(value) => Self::constant(value),
            RangeForm::Two(min, max) => Self::new(min, max),
        }
    }
}

impl From<ParticleRange> for RangeForm {
    fn from(range: ParticleRange) -> Self {
        if range.min == range.max {
            Self::One(range.min)
        } else {
            Self::Two(range.min, range.max)
        }
    }
}

impl ParticleRange {
    pub(crate) fn check(&self, path: &str) -> Checked {
        if self.min > self.max {
            return Err(EffectFieldError::new(
                path,
                format!(
                    "needs a min that is not more than the max. It got [{}, {}].",
                    self.min, self.max
                ),
            ));
        }
        Ok(())
    }
}
