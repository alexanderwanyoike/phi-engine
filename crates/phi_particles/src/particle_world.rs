use phi_core::{Entity, EntityHashMap};

use crate::EffectInstance;

/// The live effect of each entity with `Particles`.
#[derive(Debug, Default)]
pub struct ParticleWorld {
    pub(crate) instances: EntityHashMap<EffectInstance>,
    next_seed: u32,
}

impl ParticleWorld {
    pub fn instance(&self, entity: Entity) -> Option<&EffectInstance> {
        self.instances.get(&entity)
    }

    /// Gives the seeds in the order of the calls, so a run repeats and two entities with one
    /// effect do not look the same.
    pub(crate) fn next_seed(&mut self) -> u32 {
        let seed = self.next_seed;
        self.next_seed = self.next_seed.wrapping_add(1);
        seed
    }
}
