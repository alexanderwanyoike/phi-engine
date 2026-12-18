mod effect_field_error;
mod effect_value;
mod emitter_desc;
mod nearest_name;

use serde::Deserialize;
use serde_json::Value;

pub use effect_field_error::EffectFieldError;
pub use emitter_desc::EmitterDesc;

use effect_value::EffectValue;

/// A loaded `.vfx` file: the named emitters of one effect.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleEffect {
    emitters: Vec<EmitterDesc>,
}

impl ParticleEffect {
    /// Reads an effect from its JSON value.
    ///
    /// # Errors
    ///
    /// Returns the JSON path and the message of the first bad field.
    pub fn from_json(value: &Value) -> Result<Self, EffectFieldError> {
        serde_path_to_error::deserialize(EffectValue(value))
            .map_err(|error| error.inner().clone().at(error.path()))
    }

    pub fn emitters(&self) -> &[EmitterDesc] {
        &self.emitters
    }
}
