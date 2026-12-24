use phi_core::{Entity, EntityHashMap};

use crate::load_errors::LoadErrors;
use crate::EffectInstance;

/// The live effect of each entity with `Particles`.
#[derive(Debug, Default)]
pub struct ParticleWorld {
    pub(crate) instances: EntityHashMap<EffectInstance>,
    pub(crate) load_errors: LoadErrors,
}

impl ParticleWorld {
    pub fn instance(&self, entity: Entity) -> Option<&EffectInstance> {
        self.instances.get(&entity)
    }
}
