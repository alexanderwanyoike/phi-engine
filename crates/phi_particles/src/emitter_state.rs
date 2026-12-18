use phi_scene::EmitterDesc;

use crate::{ParticleRng, ParticleStore};

/// One emitter of a live effect.
#[derive(Debug, Clone)]
pub struct EmitterState {
    desc: EmitterDesc,
    store: ParticleStore,
    seed: u32,
    /// The index of the next particle, which gives the seed of that particle.
    spawned: u32,
    /// The part of a particle that the rate gave and that did not spawn yet, as
    /// `spawn_remainder` in bevy_hanabi.
    remainder: f32,
}

impl EmitterState {
    pub(crate) fn new(desc: EmitterDesc, seed: u32) -> Self {
        Self {
            desc,
            store: ParticleStore::default(),
            seed,
            spawned: 0,
            remainder: 0.0,
        }
    }

    pub fn desc(&self) -> &EmitterDesc {
        &self.desc
    }

    pub fn store(&self) -> &ParticleStore {
        &self.store
    }

    pub(crate) fn step(&mut self, dt: f32) {
        self.store.add_age(dt);
        let wanted = self.desc.rate * dt + self.remainder;
        let count = wanted.floor();
        self.remainder = wanted - count;
        let room = (self.desc.max as usize).saturating_sub(self.store.len());
        for _ in 0..(count as usize).min(room) {
            self.spawn(0.0);
        }
    }

    /// Each particle takes its random values in one fixed order from its own seed. So a change
    /// of the rate or of another particle does not change its values.
    fn spawn(&mut self, age: f32) {
        let seed = ParticleRng::hash(self.seed.wrapping_add(self.spawned));
        self.spawned = self.spawned.wrapping_add(1);
        let mut rng = ParticleRng::new(seed);
        let lifetime = rng.range(self.desc.lifetime);
        self.store.push(age, lifetime, seed);
    }
}
