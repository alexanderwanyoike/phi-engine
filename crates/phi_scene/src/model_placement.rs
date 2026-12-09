use phi_core::{Entity, Name, Tag, Transform3D, World};

use crate::prepared_models::{PreparedModel, PreparedModels};
use crate::{
    propagate_transforms, set_parent, HierarchyError, KeepTransform, Mesh3D, ModelInstance,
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
    let transform = instance
        .transform3d
        .unwrap_or_default()
        .apply(Transform3D::default());
    let root = spawn_node(world, parent, instance.name.as_deref(), transform);
    if let Some(tag) = &instance.tag {
        world.insert_component(root, Tag(tag.clone()));
    }
    world.insert_component(
        root,
        ModelInstance {
            path: instance.model.clone(),
            hidden: instance.hidden,
        },
    );

    let mut spawned = vec![root];
    let mut nodes = Vec::new();
    for (node, primitives) in prepared.nodes() {
        let parent = node.parent.map_or(root, |index| nodes[index]);
        let entity = spawn_node(world, Some(parent), Some(&node.name), node.transform);
        nodes.push(entity);
        spawned.push(entity);
        if let [mesh] = primitives {
            insert_mesh(world, entity, *mesh, instance.hidden);
        } else {
            for (index, &mesh) in primitives.iter().enumerate() {
                let name = format!("{}.primitive{index}", node.name);
                let child = spawn_node(world, Some(entity), Some(&name), Transform3D::default());
                insert_mesh(world, child, mesh, instance.hidden);
                spawned.push(child);
            }
        }
    }
    spawned
}

fn spawn_node(
    world: &mut World,
    parent: Option<Entity>,
    name: Option<&str>,
    transform: Transform3D,
) -> Entity {
    let entity = world.spawn();
    if let Some(name) = name {
        world.insert_component(entity, Name(name.to_owned()));
    }
    world.insert_component(entity, transform);
    if let Some(parent) = parent {
        set_parent(world, entity, Some(parent), KeepTransform::Local)
            .expect("a new entity under a live parent cannot fail");
    }
    entity
}

fn insert_mesh(world: &mut World, entity: Entity, mut mesh: Mesh3D, hidden: bool) {
    mesh.visible = !hidden;
    world.insert_component(entity, mesh);
}
