use phi_core::{Entity, Name, Tag, World};

use crate::model_placement_node::model_placement_nodes;

use crate::prepared_models::{PreparedModel, PreparedModels};
use crate::{
    propagate_transforms, set_parent, HierarchyError, KeepTransform, ModelInstance,
    ModelInstanceNode, SceneError,
};

/// Places a ready model from the world asset store under an optional live parent. Gives its root.
/// # Errors
/// Returns a scene error before spawning if the model or its assets are not ready.
pub fn spawn_model(
    world: &mut World,
    instance: &ModelInstanceNode,
    parent: Option<Entity>,
) -> Result<Entity, SceneError> {
    if let Some(parent) = parent.filter(|&parent| !world.is_alive(parent)) {
        return Err(HierarchyError::ParentNotFound(parent.to_u64()).into());
    }
    let prepared = PreparedModels::new(world, [instance])?;
    let root = spawn_prepared_model(world, prepared.get(&instance.model), instance, parent)[0];
    propagate_transforms(world);
    Ok(root)
}

pub(crate) fn spawn_prepared_model(
    world: &mut World,
    prepared: &PreparedModel,
    instance: &ModelInstanceNode,
    parent: Option<Entity>,
) -> Vec<Entity> {
    let nodes = model_placement_nodes(prepared, instance);
    let mut spawned = Vec::with_capacity(nodes.len());
    for node in nodes {
        let parent = node.parent_index.map(|index| spawned[index]).or(parent);
        let entity = world.spawn();
        if let Some(name) = node.name {
            world.insert_component(entity, Name(name));
        }
        if let Some(tag) = node.tag {
            world.insert_component(entity, Tag(tag));
        }
        world.insert_component(entity, node.transform);
        if let Some(mesh) = node.mesh {
            world.insert_component(entity, mesh);
        }
        if let Some(parent) = parent {
            set_parent(world, entity, Some(parent), KeepTransform::Local)
                .expect("a new entity under a live parent cannot fail");
        }
        spawned.push(entity);
    }
    world.insert_component(
        spawned[0],
        ModelInstance {
            path: instance.model.clone(),
            hidden: instance.hidden,
        },
    );
    spawned
}
