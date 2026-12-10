use std::collections::HashMap;

use phi_asset::AssetServer;
use phi_core::{Entity, World};
use phi_scene::{animator_state, Animator, AnimatorState, SceneError};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WireAnimatorData {
    #[serde(flatten)]
    state: AnimatorState,
    /// The labelled asset identifies the same clip through different glTF scene aliases.
    clip_label: Option<String>,
}

impl WireAnimatorData {
    pub(crate) fn read(world: &World, entity: Entity) -> Result<Option<Self>, SceneError> {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            return Ok(None);
        };
        let clip_label = animator
            .main
            .as_ref()
            .and_then(|main| world.get_resource::<AssetServer>()?.path(main.clip))
            .map(ToString::to_string);
        Ok(Some(Self {
            state: animator_state(world, entity.to_u64())?,
            clip_label,
        }))
    }
}

#[derive(Debug, Serialize)]
pub struct WireAnimatorUpdate {
    id: i64,
    animator: WireAnimatorData,
}

pub(crate) fn read_animator_updates(
    world: &World,
    ids: &HashMap<Entity, i64>,
) -> Result<Vec<WireAnimatorUpdate>, SceneError> {
    let mut result = Vec::new();
    for (entity, _) in world.query::<Animator>() {
        let Some(&id) = ids.get(&entity) else {
            continue;
        };
        if let Some(animator) = WireAnimatorData::read(world, entity)? {
            result.push(WireAnimatorUpdate { id, animator });
        }
    }
    Ok(result)
}
