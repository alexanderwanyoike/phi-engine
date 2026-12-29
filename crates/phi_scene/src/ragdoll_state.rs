use phi_core::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::imported_model_node::ImportedModelNode;
use crate::{descendants, BlendBack, ClipPose, PoweredPart, RigPart};

/// The state of a whole rig. The parts that a start from a bone leaves out stay animated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RagdollState {
    Off,
    Limp,
    Powered,
    Blending,
}

pub fn ragdoll_state(world: &World, model: Entity) -> RagdollState {
    let parts: Vec<Entity> = rig_part_bones(world, model)
        .into_iter()
        .map(|(part, _)| part)
        .collect();
    ragdoll_state_of_parts(world, &parts)
}

/// The state of a rig from its parts, for a caller that already has them.
pub fn ragdoll_state_of_parts(world: &World, parts: &[Entity]) -> RagdollState {
    let started: Vec<Entity> = parts
        .iter()
        .copied()
        .filter(|&part| world.get_component::<ClipPose>(part).is_some())
        .collect();
    if started.is_empty() {
        RagdollState::Off
    } else if started
        .iter()
        .any(|&part| world.get_component::<BlendBack>(part).is_some())
    {
        RagdollState::Blending
    } else if started
        .iter()
        .any(|&part| world.get_component::<PoweredPart>(part).is_some())
    {
        RagdollState::Powered
    } else {
        RagdollState::Limp
    }
}

/// The parts of the rig of `model` and their bones, in tree order.
pub fn rig_part_bones(world: &World, model: Entity) -> Vec<(Entity, &str)> {
    descendants(world, model)
        .into_iter()
        .filter(|&entity| {
            world
                .get_component::<RigPart>(entity)
                .is_some_and(|part| part.model == model)
        })
        .filter_map(|part| {
            let node = world.get_component::<ImportedModelNode>(part)?;
            Some((part, node.bone_name.as_deref()?))
        })
        .collect()
}
