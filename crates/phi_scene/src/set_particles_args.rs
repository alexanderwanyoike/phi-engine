use phi_core::Color;
use serde::{Deserialize, Serialize};

use crate::particle_tint::{read_optional_tint, write_optional_rgba};
use crate::EffectPath;

/// Adds `Particles` to an entity, or changes them. A field that is not given keeps its value.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetParticlesArgs {
    pub id: u64,
    /// Adds the component, or changes the effect of the component.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<EffectPath>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playing: Option<bool>,
    /// `[r, g, b, a]`, as the colours of an effect file.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "write_optional_rgba",
        deserialize_with = "read_optional_tint"
    )]
    pub tint: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub despawn_when_done: Option<bool>,
    /// Removes the emitter values of the entity, also for names that the effect does not have.
    /// It runs before the other fields.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reset: bool,
}
