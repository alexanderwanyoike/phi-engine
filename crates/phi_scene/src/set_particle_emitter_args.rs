use serde::{de, Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::particle_effect::read_effect;
use crate::EmitterPatch;

/// Changes the values of one emitter of the `Particles` of an entity. `reset` runs before `set`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetParticleEmitterArgs {
    pub id: u64,
    pub emitter: String,
    /// The values over the effect file. A value that is not given keeps its value.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "read_patch"
    )]
    pub set: Option<EmitterPatch>,
    /// Removes the values of the entity, so the emitter has the values of the effect file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
}

/// Reads `set` with the checks and the messages of an effect file.
fn read_patch<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<EmitterPatch>, D::Error> {
    read_effect(&Value::deserialize(deserializer)?)
        .map(Some)
        .map_err(|error| de::Error::custom(error.within("set")))
}
