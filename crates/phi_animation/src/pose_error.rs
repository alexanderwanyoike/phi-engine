use std::collections::BTreeSet;

use phi_core::{Entity, World};
use phi_scene::ModelPath;
use thiserror::Error;

use crate::SamplingError;

#[derive(Debug, Error)]
#[error("cannot sample animation pose of {entity:?} in {file}, clip {clip}: {source}")]
pub struct PoseError {
    pub animator: Entity,
    pub entity: Entity,
    pub file: ModelPath,
    pub clip: String,
    #[source]
    pub source: SamplingError,
}

#[derive(Default)]
struct PoseWarnings(BTreeSet<(String, String)>);

pub(crate) fn warn_once(world: &mut World, error: &PoseError) {
    if world
        .get_component::<PoseWarnings>(error.animator)
        .is_none()
    {
        world.insert_component(error.animator, PoseWarnings::default());
    }
    if let Some(warnings) = world.get_component_mut::<PoseWarnings>(error.animator) {
        if warnings
            .0
            .insert((error.file.to_string(), error.clip.clone()))
        {
            tracing::warn!(animator = ?error.animator, %error);
        }
    }
}
