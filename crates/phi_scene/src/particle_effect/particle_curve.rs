use serde::{Deserialize, Serialize};

use super::field_checks::{between, item, key_times, Checked};
use super::key_sampler::sample_keys;

/// A value over the life of a particle: `(t, value)` keys with a linear blend, `t` from 0 at
/// birth to 1 at death.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "CurveForm", into = "CurveForm")]
pub struct ParticleCurve {
    pub keys: Vec<(f32, f32)>,
}

impl ParticleCurve {
    pub fn new(keys: Vec<(f32, f32)>) -> Self {
        Self { keys }
    }

    /// The value at life fraction `t`.
    pub fn sample(&self, t: f32) -> f32 {
        sample_keys(&self.keys, t, |from, to, part| from + (to - from) * part)
    }
}

// An untagged form makes serde give the one message below for each wrong form.
#[derive(Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "needs a list of [t, value] keys, such as [[0, 1], [1, 0]]."
)]
enum CurveForm {
    Keys(Vec<(f32, f32)>),
}

impl From<CurveForm> for ParticleCurve {
    fn from(CurveForm::Keys(keys): CurveForm) -> Self {
        Self::new(keys)
    }
}

impl From<ParticleCurve> for CurveForm {
    fn from(curve: ParticleCurve) -> Self {
        Self::Keys(curve.keys)
    }
}

impl ParticleCurve {
    pub(crate) fn check(&self, path: &str) -> Checked {
        key_times(path, self.keys.iter().map(|(time, _)| *time), |index| {
            item(path, index)
        })
    }

    pub(crate) fn check_values(&self, path: &str, min: f32, max: f32) -> Checked {
        for (index, (_, value)) in self.keys.iter().enumerate() {
            between(&item(path, index), *value, min, max)?;
        }
        Ok(())
    }
}
