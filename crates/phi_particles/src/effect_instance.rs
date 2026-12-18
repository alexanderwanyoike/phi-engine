use phi_scene::ParticleEffect;

use crate::{EmitterState, ParticleRng};

/// The live emitters of one entity with `Particles`.
#[derive(Debug, Clone)]
pub struct EffectInstance {
    emitters: Vec<EmitterState>,
}

impl EffectInstance {
    pub(crate) fn new(effect: &ParticleEffect, seed: u32) -> Self {
        Self {
            emitters: (0_u32..)
                .zip(effect.emitters())
                .map(|(index, desc)| {
                    EmitterState::new(desc.clone(), ParticleRng::hash(seed.wrapping_add(index)))
                })
                .collect(),
        }
    }

    pub fn emitters(&self) -> &[EmitterState] {
        &self.emitters
    }

    pub(crate) fn step(&mut self, dt: f32) {
        for emitter in &mut self.emitters {
            emitter.step(dt);
        }
    }
}
