use phi_asset::Handle;

use crate::ParticleEffect;

/// Plays an effect file on its entity. `phi_particles` simulates the particles.
#[derive(Debug, Clone, PartialEq)]
pub struct Particles {
    pub effect: Handle<ParticleEffect>,
    /// With no seed, Phi gives the next seed in the order of the entities.
    pub seed: Option<u32>,
}

impl Particles {
    pub fn new(effect: Handle<ParticleEffect>) -> Self {
        Self { effect, seed: None }
    }
}
