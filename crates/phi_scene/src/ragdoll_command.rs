use phi_core::{Entity, Transform3D, World};

use crate::imported_model_node::ImportedModelNode;
use crate::{
    ancestors, descendants, BlendBack, BlendFrom, Body, BodyImpulses3D, BodyKind, ClipPose,
    InterpolatedPose3D, Joint, PhysicsRig, RagdollError, RagdollsEnabled, RigPart,
    SceneCommandResult, SceneError,
};

/// Makes each part of the rig of `id` dynamic. The pose of the bone stays, and becomes its clip
/// pose. A limp part does not change, and a part that blends becomes limp again.
pub(crate) fn start(world: &mut World, id: u64) -> Result<SceneCommandResult, SceneError> {
    let (model, parts) = rig_parts(world, id)?;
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
            if world.remove_component::<BlendBack>(part).is_some() {
                set_kind(world, part, BodyKind::Dynamic);
            }
            continue;
        }
        let pose = world
            .get_component::<Transform3D>(part)
            .copied()
            .unwrap_or_default();
        set_kind(world, part, BodyKind::Dynamic);
        world.insert_component(part, ClipPose(pose));
        // A start in a fixed step comes after the physics prepare, which gives a new body its
        // history. The first blend must start at the pose before the first dynamic step.
        world.insert_component(part, InterpolatedPose3D::new(pose));
    }
    Ok(SceneCommandResult::Updated { id })
}

/// Makes each started part of the rig of `id` kinematic, and blends it back to its clip.
pub(crate) fn stop(
    world: &mut World,
    id: u64,
    blend: f32,
) -> Result<SceneCommandResult, SceneError> {
    let (_, parts) = rig_parts(world, id)?;
    if !blend.is_finite() || blend < 0.0 {
        return Err(RagdollError::BlendTime(blend).into());
    }
    let started: Vec<_> = parts
        .into_iter()
        .filter(|&part| world.get_component::<ClipPose>(part).is_some())
        .collect();
    for &part in &started {
        match world.get_component::<BlendBack>(part).copied() {
            Some(running) if blend >= running.remaining() => {}
            // Before the first blend step, the pose of physics is still the pose to blend from.
            Some(running) => {
                let from = match running.from {
                    BlendFrom::Physics => BlendFrom::Physics,
                    _ => BlendFrom::Now,
                };
                world.insert_component(part, blend_back(blend, from));
            }
            None => {
                set_kind(world, part, BodyKind::Kinematic);
                world.insert_component(part, blend_back(blend, BlendFrom::Physics));
            }
        }
    }
    if let Some(impulses) = world.get_resource_mut::<BodyImpulses3D>() {
        impulses
            .0
            .retain(|impulse| !started.contains(&impulse.entity));
    }
    Ok(SceneCommandResult::Updated { id })
}

fn blend_back(duration: f32, from: BlendFrom) -> BlendBack {
    BlendBack {
        duration,
        elapsed: 0.0,
        from,
    }
}

fn set_kind(world: &mut World, part: Entity, kind: BodyKind) {
    if let Some(body) = world.get_component_mut::<Body>(part) {
        body.kind = kind;
    }
}

/// The model `id` and the parts of its rig.
fn rig_parts(world: &World, id: u64) -> Result<(Entity, Vec<Entity>), SceneError> {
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
    Ok((model, parts(world, model)))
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
