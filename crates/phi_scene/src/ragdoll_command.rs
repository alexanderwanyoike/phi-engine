use phi_core::{Entity, Transform3D, World};

use crate::imported_model_node::ImportedModelNode;
use crate::{
    ancestors, descendants, Body, BodyKind, ClipPose, InterpolatedPose3D, Joint, PhysicsRig,
    RagdollError, RagdollsEnabled, RigPart, SceneCommandResult, SceneError,
};

/// Makes each part of the rig of `id` dynamic. The pose of the bone stays, and becomes its clip
/// pose. A part that has started already does not change.
pub(crate) fn start(world: &mut World, id: u64) -> Result<SceneCommandResult, SceneError> {
    let model = Entity::from_u64(id);
    if !world.is_alive(model) {
        return Err(SceneError::EntityNotFound(id));
    }
    if world.get_resource::<RagdollsEnabled>().is_none() {
        return Err(RagdollError::PluginOff.into());
    }
    if world.get_component::<PhysicsRig>(model).is_none() {
        return Err(RagdollError::NoRig(id).into());
    }
    let parts = parts(world, model);
    if let Some(&part) = parts.iter().find(|&&part| {
        world.get_component::<Joint>(part).is_none() && has_part_above(world, part, model)
    }) {
        let bone = world
            .get_component::<ImportedModelNode>(part)
            .and_then(|node| node.bone_name.clone())
            .expect("the rig placed each part on a bone");
        return Err(RagdollError::PartWithoutJoint(bone).into());
    }
    for part in parts {
        if world.get_component::<ClipPose>(part).is_some() {
            continue;
        }
        let pose = world
            .get_component::<Transform3D>(part)
            .copied()
            .unwrap_or_default();
        if let Some(body) = world.get_component_mut::<Body>(part) {
            body.kind = BodyKind::Dynamic;
        }
        world.insert_component(part, ClipPose(pose));
        // A start in a fixed step comes after the physics prepare, which gives a new body its
        // history. The first blend must start at the pose before the first dynamic step.
        world.insert_component(part, InterpolatedPose3D::new(pose));
    }
    Ok(SceneCommandResult::Updated { id })
}

fn parts(world: &World, model: Entity) -> Vec<Entity> {
    descendants(world, model)
        .into_iter()
        .filter(|&entity| is_part_of(world, entity, model))
        .collect()
}

fn has_part_above(world: &World, part: Entity, model: Entity) -> bool {
    ancestors(world, part)
        .take_while(|&entity| entity != model)
        .any(|entity| is_part_of(world, entity, model))
}

fn is_part_of(world: &World, entity: Entity, model: Entity) -> bool {
    world
        .get_component::<RigPart>(entity)
        .is_some_and(|part| part.model == model)
}
