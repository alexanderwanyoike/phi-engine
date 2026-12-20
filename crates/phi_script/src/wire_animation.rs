use phi_asset::AssetServer;
use phi_core::{Entity, EntityHashMap, World};
use phi_scene::{
    animator_state, AnimationLayerState, AnimationTarget, Animator, AnimatorMarkers, AnimatorState,
    BonePathId, Playback, SceneError,
};
use serde::Serialize;

pub(crate) type AnimatorTargets = EntityHashMap<Vec<BonePathId>>;

/// The marker names of each animator, sorted.
pub(crate) type AnimatorMarkerNames = EntityHashMap<Vec<String>>;

fn marker_names(world: &World, entity: Entity) -> &[String] {
    world
        .get_component::<AnimatorMarkers>(entity)
        .map_or(&[], AnimatorMarkers::names)
}

fn target_ids(paths: &[BonePathId]) -> Vec<String> {
    paths.iter().map(ToString::to_string).collect()
}

#[derive(Debug, Serialize)]
pub struct WireAnimatorData {
    #[serde(flatten)]
    state: AnimatorState,
    /// The labelled asset identifies the same clip through different glTF scene aliases.
    clip_label: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    layers: Vec<WireLayer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    targets: Option<Vec<String>>,
    /// The marker names, only when they change.
    #[serde(skip_serializing_if = "Option::is_none")]
    markers: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct WireLayer {
    #[serde(flatten)]
    state: AnimationLayerState,
    clip_label: Option<String>,
}

fn clip_label(world: &World, playback: &Playback) -> Option<String> {
    playback
        .main
        .as_ref()
        .and_then(|main| world.get_resource::<AssetServer>()?.path(main.clip))
        .map(ToString::to_string)
}

impl WireAnimatorData {
    pub(crate) fn idle(state: &AnimatorState, paths: &[BonePathId]) -> Self {
        let mut state = state.clone();
        // An idle animator plays no clip, so its layers have no clip label.
        let layers = std::mem::take(&mut state.layers)
            .into_iter()
            .map(|state| WireLayer {
                state,
                clip_label: None,
            })
            .collect();
        Self {
            state,
            clip_label: None,
            layers,
            targets: Some(target_ids(paths)),
            markers: None,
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
        Self::read(
            world,
            entity,
            Some(&paths),
            Some(marker_names(world, entity).to_vec()),
        )
    }

    fn read(
        world: &World,
        entity: Entity,
        paths: Option<&[BonePathId]>,
        markers: Option<Vec<String>>,
    ) -> Result<Option<Self>, SceneError> {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            return Ok(None);
        };
        let mut state = animator_state(world, entity.to_u64())?;
        // The wire sends the layers with their labels in place of the layers of the state.
        let layers = std::mem::take(&mut state.layers)
            .into_iter()
            .zip(animator.layers())
            .map(|(state, layer)| WireLayer {
                state,
                clip_label: clip_label(world, &layer.playback),
            })
            .collect();
        Ok(Some(Self {
            state,
            clip_label: clip_label(world, &animator.base),
            layers,
            targets: paths.map(target_ids),
            markers,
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
    /// The marker names that changed since the accepted names.
    pub markers: Vec<(Entity, Vec<String>)>,
}

/// Keeps the marker names of an accepted step. An entity with no Animator leaves the map.
pub(crate) fn accept_marker_names(
    accepted: &mut AnimatorMarkerNames,
    world: &World,
    changed: Vec<(Entity, Vec<String>)>,
) {
    accepted.retain(|&entity, _| world.get_component::<Animator>(entity).is_some());
    accepted.extend(changed);
}

pub(crate) fn read_animator_updates(
    world: &World,
    ids: &EntityHashMap<i64>,
    accepted: &AnimatorTargets,
    accepted_markers: &AnimatorMarkerNames,
    retry: bool,
) -> Result<AnimatorUpdates, SceneError> {
    let mut grouped = AnimatorTargets::default();
    for (_, target) in world.query::<AnimationTarget>() {
        grouped
            .entry(target.animator)
            .or_default()
            .push(target.path);
    }
    let mut updates = Vec::new();
    let mut targets = AnimatorTargets::default();
    let mut markers = Vec::new();
    for (entity, _) in world.query::<Animator>() {
        let Some(&id) = ids.get(&entity) else {
            continue;
        };
        let mut paths = grouped.remove(&entity).unwrap_or_default();
        paths.sort_unstable();
        let changed = retry || accepted.get(&entity) != Some(&paths);
        let names = marker_names(world, entity);
        let names_changed =
            retry || accepted_markers.get(&entity).map(Vec::as_slice) != Some(names);
        if let Some(animator) = WireAnimatorData::read(
            world,
            entity,
            changed.then_some(&paths[..]),
            names_changed.then(|| names.to_vec()),
        )? {
            updates.push(WireAnimatorUpdate { id, animator });
        }
        targets.insert(entity, paths);
        if names_changed {
            markers.push((entity, names.to_vec()));
        }
    }
    Ok(AnimatorUpdates {
        updates,
        targets,
        markers,
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
