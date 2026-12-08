use phi_core::{Entity, World};
use serde::{Deserialize, Serialize};

// These opt-out markers follow Bevy 0.18.1 (MIT or Apache-2.0). See THIRD_PARTY.md.
#[derive(Debug, Clone, Copy)]
pub struct NotShadowCaster;

#[derive(Debug, Clone, Copy)]
pub struct NotShadowReceiver;

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowMarkerPatch {
    pub not_shadow_caster: Option<bool>,
    pub not_shadow_receiver: Option<bool>,
}

impl ShadowMarkerPatch {
    pub(crate) fn apply(self, world: &mut World, entity: Entity) {
        match self.not_shadow_caster {
            Some(true) => {
                world.insert_component(entity, NotShadowCaster);
            }
            Some(false) => {
                world.remove_component::<NotShadowCaster>(entity);
            }
            None => {}
        }
        match self.not_shadow_receiver {
            Some(true) => {
                world.insert_component(entity, NotShadowReceiver);
            }
            Some(false) => {
                world.remove_component::<NotShadowReceiver>(entity);
            }
            None => {}
        }
    }
}
