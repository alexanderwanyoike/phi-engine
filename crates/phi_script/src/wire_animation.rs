use std::collections::HashMap;

use phi_asset::AssetServer;
use phi_core::{Entity, World};
use phi_scene::{animator_state, AnimationTarget, Animator, AnimatorState, BonePathId, SceneError};
use serde::Serialize;

pub(crate) type AnimatorTargets = HashMap<Entity, Vec<BonePathId>>;

fn target_ids(paths: &[BonePathId]) -> Vec<String> {
    paths.iter().map(ToString::to_string).collect()
}

#[derive(Debug, Serialize)]
pub struct WireAnimatorData {
    #[serde(flatten)]
    state: AnimatorState,
    /// The labelled asset identifies the same clip through different glTF scene aliases.
    clip_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    targets: Option<Vec<String>>,
}

impl WireAnimatorData {
    pub(crate) fn idle(state: &AnimatorState, paths: &[BonePathId]) -> Self {
        Self {
            state: state.clone(),
            clip_label: None,
            targets: Some(target_ids(paths)),
        }
    }

    pub(crate) fn read_new(world: &World, entity: Entity) -> Result<Option<Self>, SceneError> {
        if world.get_component::<Animator>(entity).is_none() {
            return Ok(None);
        }
        let mut paths: Vec<_> = world
            .query::<AnimationTarget>()
            .into_iter()
            .filter(|(_, target)| target.animator == entity)
            .map(|(_, target)| target.path)
            .collect();
        paths.sort_unstable();
        Self::read(world, entity, Some(&paths))
    }

    fn read(
        world: &World,
        entity: Entity,
        paths: Option<&[BonePathId]>,
    ) -> Result<Option<Self>, SceneError> {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            return Ok(None);
        };
        let clip_label = animator
            .base
            .main
            .as_ref()
            .and_then(|main| world.get_resource::<AssetServer>()?.path(main.clip))
            .map(ToString::to_string);
        Ok(Some(Self {
            state: animator_state(world, entity.to_u64())?,
            clip_label,
            targets: paths.map(target_ids),
        }))
    }
}

#[derive(Debug, Serialize)]
pub struct WireAnimatorUpdate {
    id: i64,
    animator: WireAnimatorData,
}

pub(crate) struct AnimatorUpdates {
    pub updates: Vec<WireAnimatorUpdate>,
    pub targets: AnimatorTargets,
}

pub(crate) fn read_animator_updates(
    world: &World,
    ids: &HashMap<Entity, i64>,
    accepted: &AnimatorTargets,
    retry: bool,
) -> Result<AnimatorUpdates, SceneError> {
    let mut grouped = AnimatorTargets::new();
    for (_, target) in world.query::<AnimationTarget>() {
        grouped
            .entry(target.animator)
            .or_default()
            .push(target.path);
    }
    let mut updates = Vec::new();
    let mut targets = AnimatorTargets::new();
    for (entity, _) in world.query::<Animator>() {
        let Some(&id) = ids.get(&entity) else {
            continue;
        };
        let mut paths = grouped.remove(&entity).unwrap_or_default();
        paths.sort_unstable();
        let changed = retry || accepted.get(&entity) != Some(&paths);
        if let Some(animator) =
            WireAnimatorData::read(world, entity, changed.then_some(&paths[..]))?
        {
            updates.push(WireAnimatorUpdate { id, animator });
        }
        targets.insert(entity, paths);
    }
    Ok(AnimatorUpdates { updates, targets })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
