use serde::Deserialize;

use super::field_checks::{field, Checked};
use super::{ParticleCurve, ParticleRange};

/// A start value for each particle, times an optional curve over its life.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "LifeValueForm")]
pub struct LifeValue {
    pub start: ParticleRange,
    pub curve: Option<ParticleCurve>,
}

impl LifeValue {
    pub fn new(start: ParticleRange, curve: Option<ParticleCurve>) -> Self {
        Self { start, curve }
    }

    pub fn constant(value: f32) -> Self {
        Self::new(ParticleRange::constant(value), None)
    }

    /// The factor at life fraction `t` for the start value of a particle.
    pub fn scale_at(&self, t: f32) -> f32 {
        self.curve.as_ref().map_or(1.0, |curve| curve.sample(t))
    }
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = r#"needs a number, [min, max] or {"start": range, "curve": curve}, such as {"start": 0.2, "curve": [[0, 1], [1, 0]]}."#
)]
enum LifeValueForm {
    Range(ParticleRange),
    Curved(CurvedValue),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CurvedValue {
    start: ParticleRange,
    curve: ParticleCurve,
}

impl From<LifeValueForm> for LifeValue {
    fn from(form: LifeValueForm) -> Self {
        match form {
            LifeValueForm::Range(start) => Self::new(start, None),
            LifeValueForm::Curved(CurvedValue { start, curve }) => Self::new(start, Some(curve)),
        }
    }
}

impl LifeValue {
    pub(crate) fn check(&self, path: &str) -> Checked {
        self.start.check(path)?;
        match &self.curve {
            Some(curve) => curve.check(&field(path, "curve")),
            None => Ok(()),
        }
    }
}
