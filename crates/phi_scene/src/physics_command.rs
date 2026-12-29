use phi_core::{Entity, World};

use crate::physics::{
    changes_joint, check_live_joined_bodies, check_live_model, insert_joint, refuse_part_change,
    remove_unused_poses, validate_entity_layers, validate_joint_fields, validate_physics_entity,
    NodeParts,
};
use crate::{
    CollisionLayerNames, EntityNode, Joint, JointFile, JointRest, SceneCommandResult, SceneError,
};

/// Adds, changes or removes one physics component, with the checks of the scene loader. `field`
/// is the name of the component in the scene file.
pub(crate) fn set_component<T: Clone + PartialEq + 'static>(
    world: &mut World,
    id: u64,
    field: &str,
    component: Option<T>,
    patch_node: impl FnOnce(&mut EntityNode, Option<T>),
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    if component.is_none() && world.get_component::<T>(entity).is_none() {
        return Ok(SceneCommandResult::Updated { id });
    }
    if component.as_ref() != world.get_component::<T>(entity) {
        refuse_part_change(world, entity, field)?;
    }
    let mut node = EntityNode::from_entity(world, entity)?;
    patch_node(&mut node, component.clone());
    check_change(world, entity, &node, component.is_some())?;
    if let Some(component) = component {
        world.insert_component(entity, component);
    } else {
        world.remove_component::<T>(entity);
    }
    remove_unused_poses(world, entity);
    Ok(SceneCommandResult::Updated { id })
}

/// Adds, changes or removes the joint, with the checks of the scene loader.
pub(crate) fn set_joint(
    world: &mut World,
    id: u64,
    joint: Option<Box<JointFile>>,
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    let is_change = match &joint {
        Some(joint) => changes_joint(world, entity, joint),
        None => world.get_component::<Joint>(entity).is_some(),
    };
    if is_change {
        refuse_part_change(world, entity, "joint")?;
    }
    if let Some(joint) = joint {
        let mut node = EntityNode::from_entity(world, entity)?;
        node.joint = Some(*joint.clone());
        check_change(world, entity, &node, true)?;
        insert_joint(world, entity, &joint);
    } else {
        world.remove_component::<Joint>(entity);
        world.remove_component::<JointRest>(entity);
    }
    remove_unused_poses(world, entity);
    Ok(SceneCommandResult::Updated { id })
}

/// Checks `changed`, the entity after the change, with the rules of the scene loader.
fn check_change(
    world: &World,
    entity: Entity,
    changed: &EntityNode,
    has_component: bool,
) -> Result<(), SceneError> {
    let id = entity.to_u64();
    validate_physics_entity(changed, "entities[0]")
        .and_then(|()| validate_joint_fields(&NodeParts::new(changed), "entities[0]"))
        .map_err(|error| error.at_entity(id))?;
    world
        .get_resource::<CollisionLayerNames>()
        .map_or_else(
            || validate_entity_layers(changed, "entities[0]", &CollisionLayerNames::default()),
            |layers| validate_entity_layers(changed, "entities[0]", layers),
        )
        .map_err(|error| error.at_entity(id))?;
    if has_component {
        check_live_model(world, entity, changed)?;
    }
    check_live_joined_bodies(world, entity, changed)
}
