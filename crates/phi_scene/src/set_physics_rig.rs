use phi_core::{Entity, World};

use crate::prepared_models::PreparedModels;
use crate::rig_check::check_rig;
use crate::rig_placement::place_rig_parts;
use crate::{
    descendants, rig_part_bones, BlendBack, Body, BodyImpulses3D, ClipPose, Collider3D,
    CollisionExceptions, InterpolatedPose3D, Joint, JointDrive3D, JointRest, ModelInstance,
    PhysicsRig, PhysicsRigFile, PoweredPart, RagdollError, RagdollsEnabled, RigPart,
    SceneCommandResult, SceneError,
};

/// Gives the model `id` the rig `file`, with the checks of a load. A new rig stops the ragdoll at
/// once and makes new parts. The same rig changes nothing.
pub(crate) fn set_physics_rig(
    world: &mut World,
    id: u64,
    file: PhysicsRigFile,
) -> Result<SceneCommandResult, SceneError> {
    let model = Entity::from_u64(id);
    if !world.is_alive(model) {
        return Err(SceneError::EntityNotFound(id));
    }
    if world.get_resource::<RagdollsEnabled>().is_none() {
        return Err(RagdollError::PluginOff.into());
    }
    let (Some(rig), Some(instance)) = (
        world.get_component::<PhysicsRig>(model),
        world.get_component::<ModelInstance>(model),
    ) else {
        return Err(RagdollError::NoRig(id).into());
    };
    if rig.file == file {
        return Ok(SceneCommandResult::Updated { id });
    }
    let mut node = instance.to_node(world, model)?;
    node.physics_rig = Some(file.clone());
    let prepared = PreparedModels::new(world, [&node])?;
    check_rig(world, &node, prepared.get(&node.model), "model")?;
    replace_rig(world, model, file);
    Ok(SceneCommandResult::Updated { id })
}

/// Gives `model` the rig `file`, which passed the checks of a load.
pub(crate) fn replace_rig(world: &mut World, model: Entity, file: PhysicsRigFile) {
    remove_parts(world, model);
    if let Some(rig) = world.get_component_mut::<PhysicsRig>(model) {
        rig.file = file;
    }
    place_rig_parts(world, &[model]);
    let tree: Vec<Entity> = std::iter::once(model)
        .chain(descendants(world, model))
        .collect();
    crate::physics::set_joint_rests(world, &tree);
}

/// The bones of the old parts keep only their clip. The clip pose goes back at once, as in a stop
/// with no blend, because an animator moves only the bones of its tracks.
fn remove_parts(world: &mut World, model: Entity) {
    let parts: Vec<Entity> = rig_part_bones(world, model)
        .into_iter()
        .map(|(part, _)| part)
        .collect();
    if let Some(impulses) = world.get_resource_mut::<BodyImpulses3D>() {
        impulses
            .0
            .retain(|impulse| !parts.contains(&impulse.entity));
    }
    for part in parts {
        if let Some(&ClipPose(pose)) = world.get_component::<ClipPose>(part) {
            world.insert_component(part, pose);
        }
        world.remove_component::<Body>(part);
        world.remove_component::<Collider3D>(part);
        world.remove_component::<Joint>(part);
        world.remove_component::<JointRest>(part);
        world.remove_component::<JointDrive3D>(part);
        world.remove_component::<CollisionExceptions>(part);
        world.remove_component::<RigPart>(part);
        world.remove_component::<ClipPose>(part);
        world.remove_component::<PoweredPart>(part);
        world.remove_component::<BlendBack>(part);
        world.remove_component::<InterpolatedPose3D>(part);
    }
}
