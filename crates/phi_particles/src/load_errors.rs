use std::collections::HashMap;

use phi_asset::{AssetError, AssetServer, Handle};
use phi_core::World;
use phi_scene::{effect_load_error, ParticleEffect};

/// The load error of each effect for one asset revision. Each step reads the error for each
/// entity with particles, and the error of an effect and its images changes only when a load
/// starts or ends, which gives a new revision.
#[derive(Debug, Default)]
pub(crate) struct LoadErrors {
    revision: Option<u64>,
    errors: HashMap<Handle<ParticleEffect>, Option<AssetError>>,
}

impl LoadErrors {
    pub fn of(&mut self, world: &World, effect: Handle<ParticleEffect>) -> Option<&AssetError> {
        let server = world.get_resource::<AssetServer>()?;
        if self.revision != Some(server.revision()) {
            self.errors.clear();
            self.revision = Some(server.revision());
        }
        self.errors
            .entry(effect)
            .or_insert_with(|| effect_load_error(server, effect))
            .as_ref()
    }
}
