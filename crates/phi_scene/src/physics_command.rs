use phi_core::{Entity, World};

use crate::physics::{
    check_live_joined_bodies, check_live_model, refuse_part_change, remove_unused_poses,
    validate_entity_layers, validate_joint_fields, validate_physics_entity, NodeParts,
};
use crate::{CollisionLayerNames, EntityNode, SceneCommandResult, SceneError};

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
    let changes = component.as_ref() != world.get_component::<T>(entity);
    refuse_part_change(world, entity, field, changes)?;
    let mut node = EntityNode::from_entity(world, entity)?;
    patch_node(&mut node, component.clone());
    validate_physics_entity(&node, "entities[0]")
        .and_then(|()| validate_joint_fields(&NodeParts::new(&node), "entities[0]"))
        .map_err(|error| error.at_entity(id))?;
    world
        .get_resource::<CollisionLayerNames>()
        .map_or_else(
            || validate_entity_layers(&node, "entities[0]", &CollisionLayerNames::default()),
            |layers| validate_entity_layers(&node, "entities[0]", layers),
        )
        .map_err(|error| error.at_entity(id))?;
    if component.is_some() {
        check_live_model(world, entity, &node)?;
    }
    check_live_joined_bodies(world, entity, &node)?;
    if let Some(component) = component {
        world.insert_component(entity, component);
    } else {
        world.remove_component::<T>(entity);
    }
    remove_unused_poses(world, entity);
    Ok(SceneCommandResult::Updated { id })
}
