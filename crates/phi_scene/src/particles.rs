use phi_asset::Handle;
use phi_core::Color;

use crate::{ParticleAction, ParticleEffect};

/// Plays an effect file on its entity. `phi_particles` simulates the particles.
#[derive(Debug, Clone, PartialEq)]
pub struct Particles {
    pub effect: Handle<ParticleEffect>,
    /// An effect that does not play spawns no particles, and its live particles age.
    pub playing: bool,
    /// With no seed, Phi gives the next seed in the order of the entities.
    pub seed: Option<u32>,
    /// Multiplies the colour of each particle.
    pub tint: Color,
    /// The entity despawns when the effect is finished.
    pub despawn_when_done: bool,
    // Only the methods below add actions, so `phi_particles` takes each action once.
    actions: Vec<ParticleAction>,
}

impl Particles {
    pub fn new(effect: Handle<ParticleEffect>) -> Self {
        Self {
            effect,
            playing: true,
            seed: None,
            tint: Color::WHITE,
            despawn_when_done: false,
            actions: Vec::new(),
        }
    }

    pub fn burst(&mut self, emitter: &str, count: u32) {
        self.actions.push(ParticleAction::Burst {
            emitter: emitter.to_owned(),
            count,
        });
    }

    pub fn clear(&mut self) {
        self.actions.push(ParticleAction::Clear);
    }

    /// Gives the actions since the last call, in their order.
    pub fn take_actions(&mut self) -> Vec<ParticleAction> {
        std::mem::take(&mut self.actions)
    }
}
