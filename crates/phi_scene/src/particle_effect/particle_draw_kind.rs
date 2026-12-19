use serde::{Deserialize, Serialize};

use super::field_checks::{field, more_than, Checked};

/// How the renderer draws each particle of an emitter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "DrawForm", into = "DrawForm")]
pub enum ParticleDrawKind {
    #[default]
    Billboard,
    /// A quad with a length of `size + |velocity| * stretch` along the velocity.
    Velocity {
        stretch: f32,
    },
    Flat,
    Ribbon,
}

// serde ignores the other fields of a unit variant in a tagged enum, so each kind is a struct.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum DrawForm {
    Billboard {},
    Velocity {
        #[serde(default = "default_stretch")]
        stretch: f32,
    },
    Flat {},
    Ribbon {},
}

fn default_stretch() -> f32 {
    1.0
}

impl From<ParticleDrawKind> for DrawForm {
    fn from(kind: ParticleDrawKind) -> Self {
        match kind {
            ParticleDrawKind::Billboard => Self::Billboard {},
            ParticleDrawKind::Velocity { stretch } => Self::Velocity { stretch },
            ParticleDrawKind::Flat => Self::Flat {},
            ParticleDrawKind::Ribbon => Self::Ribbon {},
        }
    }
}

impl From<DrawForm> for ParticleDrawKind {
    fn from(form: DrawForm) -> Self {
        match form {
            DrawForm::Billboard {} => Self::Billboard,
            DrawForm::Velocity { stretch } => Self::Velocity { stretch },
            DrawForm::Flat {} => Self::Flat,
            DrawForm::Ribbon {} => Self::Ribbon,
        }
    }
}

impl ParticleDrawKind {
    pub(crate) fn check(&self, path: &str) -> Checked {
        match *self {
            Self::Velocity { stretch } => more_than(&field(path, "stretch"), stretch, 0.0),
            Self::Billboard | Self::Flat | Self::Ribbon => Ok(()),
        }
    }
}
