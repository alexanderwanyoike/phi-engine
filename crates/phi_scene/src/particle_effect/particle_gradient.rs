use phi_core::Color;
use serde::{Deserialize, Serialize};

use super::field_checks::{key_times, Checked};
use super::key_sampler::sample_keys;
use super::EffectFieldError;

/// A linear colour over the life of a particle: `(t, colour)` keys, `t` from 0 to 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "GradientForm", into = "GradientForm")]
pub struct ParticleGradient {
    pub keys: Vec<(f32, Color)>,
}

impl ParticleGradient {
    pub fn new(keys: Vec<(f32, Color)>) -> Self {
        Self { keys }
    }

    pub fn constant(color: Color) -> Self {
        Self::new(vec![(0.0, color)])
    }

    /// The colour at life fraction `t`.
    pub fn sample(&self, t: f32) -> Color {
        sample_keys(&self.keys, t, |from, to, part| {
            let blend = |from: f32, to: f32| from + (to - from) * part;
            Color::rgba(
                blend(from.r, to.r),
                blend(from.g, to.g),
                blend(from.b, to.b),
                blend(from.a, to.a),
            )
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(
    untagged,
    expecting = "needs a colour [r, g, b, a] or a list of [t, colour] keys, such as [[0, [1, 1, 1, 1]], [1, [1, 1, 1, 0]]]."
)]
enum GradientForm {
    Colour([f32; 4]),
    Keys(Vec<(f32, [f32; 4])>),
}

fn color([r, g, b, a]: [f32; 4]) -> Color {
    Color::rgba(r, g, b, a)
}

impl From<ParticleGradient> for GradientForm {
    fn from(gradient: ParticleGradient) -> Self {
        match gradient.keys.as_slice() {
            [(time, value)] if *time == 0.0 => Self::Colour(rgba(*value)),
            keys => Self::Keys(
                keys.iter()
                    .map(|(time, value)| (*time, rgba(*value)))
                    .collect(),
            ),
        }
    }
}

fn rgba(color: Color) -> [f32; 4] {
    [color.r, color.g, color.b, color.a]
}

impl From<GradientForm> for ParticleGradient {
    fn from(form: GradientForm) -> Self {
        match form {
            GradientForm::Colour(value) => Self::constant(color(value)),
            GradientForm::Keys(keys) => Self::new(
                keys.into_iter()
                    .map(|(time, value)| (time, color(value)))
                    .collect(),
            ),
        }
    }
}

impl ParticleGradient {
    /// Gives the path of the gradient, not of a key, because one colour is also a gradient.
    pub(crate) fn check(&self, path: &str) -> Checked {
        key_times(path, self.keys.iter().map(|(time, _)| *time), |_| {
            path.to_owned()
        })?;
        for (_, color) in &self.keys {
            if let Some(value) = [color.r, color.g, color.b].into_iter().find(|v| *v < 0.0) {
                return Err(EffectFieldError::new(
                    path,
                    format!("needs colour values of 0 or more. It got {value}."),
                ));
            }
            if !(0.0..=1.0).contains(&color.a) {
                return Err(EffectFieldError::new(
                    path,
                    format!("needs an alpha from 0 to 1. It got {}.", color.a),
                ));
            }
        }
        Ok(())
    }
}
