mod effect_field_error;
mod effect_key;
mod effect_value;
mod effect_vector;
mod emission_shape;
mod emitter_desc;
mod emitter_patch;
mod field_checks;
mod key_sampler;
mod life_value;
mod nearest_name;
mod particle_blend;
mod particle_burst;
mod particle_curve;
mod particle_draw_kind;
mod particle_flipbook;
mod particle_gradient;
mod particle_range;
mod particle_shape;
mod particle_space;

use std::collections::BTreeMap;

use phi_asset::{AssetError, AssetPath, Handle};
use phi_core::Color;
use serde::Deserialize;
use serde_json::Value;

use crate::Image;

pub(crate) use effect_field_error::EffectFieldError;
pub use emission_shape::EmissionShape;
pub use emitter_desc::EmitterDesc;
pub use emitter_patch::EmitterPatch;
pub use life_value::LifeValue;
pub use particle_blend::ParticleBlend;
pub use particle_burst::ParticleBurst;
pub use particle_curve::ParticleCurve;
pub use particle_draw_kind::ParticleDrawKind;
pub use particle_flipbook::ParticleFlipbook;
pub use particle_gradient::ParticleGradient;
pub use particle_range::ParticleRange;
pub use particle_shape::ParticleShape;
pub use particle_space::ParticleSpace;

use effect_value::EffectValue;
use field_checks::{field, item};

const MAX_EMITTERS: usize = 16;

/// Reads a colour `[r, g, b, a]` with the checks of a gradient colour in an effect file.
pub(crate) fn read_color(value: &Value) -> Result<Color, EffectFieldError> {
    let [r, g, b, a]: [f32; 4] = serde_path_to_error::deserialize(EffectValue(value))
        .map_err(|error| error.inner().clone().at(error.path()))?;
    let color = Color::rgba(r, g, b, a);
    ParticleGradient::constant(color).check("")?;
    Ok(color)
}

/// A loaded `.vfx` file with the named emitters of one effect.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleEffect {
    emitters: Vec<EmitterDesc>,
}

impl ParticleEffect {
    /// Reads and validates an effect from its JSON value.
    pub(crate) fn from_json(value: &Value) -> Result<Self, EffectFieldError> {
        let effect: Self = serde_path_to_error::deserialize(EffectValue(value))
            .map_err(|error| error.inner().clone().at(error.path()))?;
        effect.validate()?;
        Ok(effect)
    }

    /// Checks the ranges and the rules between fields that the JSON form cannot give.
    pub(crate) fn validate(&self) -> Result<(), EffectFieldError> {
        let count = self.emitters.len();
        if !(1..=MAX_EMITTERS).contains(&count) {
            return Err(EffectFieldError::new(
                "emitters",
                format!("needs 1 to {MAX_EMITTERS} emitters. It got {count}."),
            ));
        }
        for (index, emitter) in self.emitters.iter().enumerate() {
            let path = item("emitters", index);
            emitter.check(&path)?;
            if let Some(first) = self.emitters[..index]
                .iter()
                .position(|other| other.name == emitter.name)
            {
                return Err(EffectFieldError::new(
                    field(&path, "name"),
                    format!(
                        "emitters[{first}] has the name \"{}\" too. Give each emitter a different name.",
                        emitter.name
                    ),
                ));
            }
        }
        Ok(())
    }

    pub fn emitters(&self) -> &[EmitterDesc] {
        &self.emitters
    }

    /// The emitters with the patches of an entity, by emitter name. A patch that makes a bad
    /// emitter is not used, and the first one gives the error.
    pub(crate) fn patched_emitters(
        &self,
        patches: &BTreeMap<String, EmitterPatch>,
    ) -> (Vec<EmitterDesc>, Option<EffectFieldError>) {
        let mut error = None;
        let emitters = self
            .emitters
            .iter()
            .map(|emitter| {
                let Some(patch) = patches.get(&emitter.name) else {
                    return emitter.clone();
                };
                let patched = patch.apply(emitter);
                match patched.check(&field("particles.emitters", &emitter.name)) {
                    Ok(()) => patched,
                    Err(bad) => {
                        error.get_or_insert(bad);
                        emitter.clone()
                    }
                }
            })
            .collect();
        (emitters, error)
    }

    pub(crate) fn link_images(
        &mut self,
        mut link: impl FnMut(&AssetPath) -> Result<Handle<Image>, AssetError>,
    ) -> Result<(), AssetError> {
        for emitter in &mut self.emitters {
            emitter.link_image(&mut link)?;
        }
        Ok(())
    }
}
