mod effect_field_error;
mod effect_value;
mod effect_vector;
mod emission_shape;
mod emitter_desc;
mod life_value;
mod nearest_name;
mod particle_blend;
mod particle_burst;
mod particle_curve;
mod particle_draw;
mod particle_flipbook;
mod particle_gradient;
mod particle_range;
mod particle_shape;
mod particle_space;

use serde::Deserialize;
use serde_json::Value;

pub use effect_field_error::EffectFieldError;
pub use emission_shape::EmissionShape;
pub use emitter_desc::EmitterDesc;
pub use life_value::LifeValue;
pub use particle_blend::ParticleBlend;
pub use particle_burst::ParticleBurst;
pub use particle_curve::ParticleCurve;
pub use particle_draw::ParticleDraw;
pub use particle_flipbook::ParticleFlipbook;
pub use particle_gradient::ParticleGradient;
pub use particle_range::ParticleRange;
pub use particle_shape::ParticleShape;
pub use particle_space::ParticleSpace;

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
