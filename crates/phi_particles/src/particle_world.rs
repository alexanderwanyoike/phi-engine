use phi_core::{Entity, EntityHashMap};

use crate::EffectInstance;

/// The live effect of each entity with `Particles`.
#[derive(Debug, Default)]
pub struct ParticleWorld {
    pub(crate) instances: EntityHashMap<EffectInstance>,
}

impl ParticleWorld {
    pub fn instance(&self, entity: Entity) -> Option<&EffectInstance> {
        self.instances.get(&entity)
    }
}
