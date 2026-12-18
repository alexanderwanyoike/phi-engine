use phi_scene::EmitterDesc;

use crate::ParticleStore;

/// One emitter of a live effect.
#[derive(Debug, Clone)]
pub struct EmitterState {
    desc: EmitterDesc,
    store: ParticleStore,
    /// The part of a particle that the rate gave and that did not spawn yet, as
    /// `spawn_remainder` in bevy_hanabi.
    remainder: f32,
}

impl EmitterState {
    pub(crate) fn new(desc: EmitterDesc) -> Self {
        Self {
            desc,
            store: ParticleStore::default(),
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
            self.store.push(0.0, self.desc.lifetime.min);
        }
    }
}
