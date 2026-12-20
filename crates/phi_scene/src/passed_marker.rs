use phi_core::World;
use serde::Serialize;

use crate::animation_command::animator;
use crate::{MarkerEvents, ModelPath, SceneError};

/// A marker that the last fixed step passed, for agents.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PassedMarker {
    pub name: String,
    pub clip: String,
    pub from: ModelPath,
    pub layer: Option<String>,
    pub time: f32,
    pub weight: f32,
}

/// The markers of the animator `id` in the last fixed step. Before the first step after a scene
/// load there are none.
///
/// # Errors
/// Returns an error if the entity has no animator.
pub fn passed_markers(world: &World, id: u64) -> Result<Vec<PassedMarker>, SceneError> {
    let (entity, _) = animator(world, id)?;
    let Some(events) = world.get_resource::<MarkerEvents>() else {
        return Ok(Vec::new());
    };
    Ok(events
        .0
        .iter()
        .filter(|event| event.entity == entity)
        .map(|event| PassedMarker {
            name: event.name.to_string(),
            clip: event.clip.clone(),
            from: event.file.clone(),
            layer: event.layer.clone(),
            time: event.time,
            weight: event.weight,
        })
        .collect())
}
