use std::collections::BTreeMap;

use phi_core::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::animation_command::animator;
use crate::{
    AnimatorMarkers, ClipMarkerTimes, MarkerFile, MarkerSource, ModelPath, SceneError,
    SceneSourcePath,
};

/// The markers of an animator, for agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimatorMarkersState {
    pub markers: ClipMarkerTimes,
    pub clip_files: BTreeMap<ModelPath, ClipMarkerTimes>,
    /// `None` for a model that no scene or prefab placed.
    pub source: Option<MarkerSourceState>,
}

/// The file and the JSON path of the placement that gave the markers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkerSourceState {
    /// `None` for a scene with no file.
    pub file: Option<String>,
    pub node: String,
}

impl MarkerSourceState {
    pub fn of(world: &World, source: &MarkerSource) -> Self {
        Self {
            file: match &source.file {
                MarkerFile::Scene => world
                    .get_resource::<SceneSourcePath>()
                    .map(|path| path.0.clone()),
                MarkerFile::Prefab(path) => Some(path.as_str().to_owned()),
            },
            node: source.node.clone(),
        }
    }
}

/// Reads the markers of the animator `id`.
///
/// # Errors
/// Returns an error if the entity has no animator.
pub fn animator_markers(world: &World, id: u64) -> Result<AnimatorMarkersState, SceneError> {
    let (entity, animator) = animator(world, id)?;
    Ok(markers_state(world, entity, &animator.model))
}

/// `model` is the placed model of the animator.
pub(crate) fn markers_state(
    world: &World,
    entity: Entity,
    model: &ModelPath,
) -> AnimatorMarkersState {
    let markers = world.get_component::<AnimatorMarkers>(entity);
    let file = markers
        .and_then(|markers| markers.to_file(model))
        .unwrap_or_default();
    let source = markers
        .and_then(AnimatorMarkers::source)
        .map(|source| MarkerSourceState::of(world, source));
    AnimatorMarkersState {
        markers: file.markers,
        clip_files: file.clip_files,
        source,
    }
}
