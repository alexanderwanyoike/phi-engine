use phi_core::{Entity, World};

use crate::physics::{validate_collision_layers, validate_physics_fields};
use crate::{CollisionLayerNames, EntityNode, SceneCommandResult, SceneError};

pub(crate) fn set_collider<T: Clone + 'static>(
    world: &mut World,
    id: u64,
    collider: Option<T>,
    patch_node: impl FnOnce(&mut EntityNode, Option<T>),
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    let mut node = EntityNode::from_entity(world, entity);
    patch_node(&mut node, collider.clone());
    let node = crate::SceneNode::from(node);
    let nodes = std::slice::from_ref(&node);
    validate_physics_fields(nodes).map_err(|error| error.at_entity(id))?;
    world
        .get_resource::<CollisionLayerNames>()
        .map_or_else(
            || validate_collision_layers(nodes, &CollisionLayerNames::default()),
            |layers| validate_collision_layers(nodes, layers),
        )
        .map_err(|error| error.at_entity(id))?;
    if let Some(collider) = collider {
        world.insert_component(entity, collider);
    } else {
        world.remove_component::<T>(entity);
    }
    Ok(SceneCommandResult::Updated { id })
}
