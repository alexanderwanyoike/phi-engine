use phi_core::Color;
use serde::Deserialize;

/// A linear colour over the life of a particle: `(t, colour)` keys, `t` from 0 to 1.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "GradientForm")]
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
}

#[derive(Deserialize)]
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
