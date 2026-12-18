use phi_scene::ParticleEffect;

use crate::EmitterState;

/// The live emitters of one entity with `Particles`.
#[derive(Debug, Clone)]
pub struct EffectInstance {
    emitters: Vec<EmitterState>,
}

impl EffectInstance {
    pub(crate) fn new(effect: &ParticleEffect) -> Self {
        Self {
            emitters: effect
                .emitters()
                .iter()
                .cloned()
                .map(EmitterState::new)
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
