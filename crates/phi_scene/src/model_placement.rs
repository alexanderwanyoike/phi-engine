use std::collections::HashSet;

use phi_core::{Entity, Name, Tag, World};

use crate::imported_model_node::ImportedModelNode;
use crate::marker_check::check_animator;
use crate::model_placement_node::model_placement_nodes;
use crate::physics::set_joint_rests;
use crate::rig_check::check_rig;
use crate::rig_placement::place_rig_parts;

use crate::prepared_models::{PreparedModel, PreparedModels};
use crate::{
    propagate_transforms, set_parent, AnimationTarget, Animator, AnimatorMarkers, HierarchyError,
    KeepTransform, MarkerSource, ModelInstance, ModelInstanceNode, PhysicsRig, SceneError,
    SkinnedMesh3D,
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
    instance.resolve_view_layer(crate::view_layer_names(world), "model")?;
    let prepared = PreparedModels::new(world, [instance])?;
    check_animator(world, instance, "model")?;
    check_rig(world, instance, prepared.get(&instance.model), "model")?;
    let tree = spawn_prepared_model(world, prepared.get(&instance.model), instance, parent, None);
    place_rig_parts(world, &tree[..1]);
    set_joint_rests(world, &tree);
    propagate_transforms(world);
    Ok(tree[0])
}

pub(crate) fn spawn_prepared_model(
    world: &mut World,
    prepared: &PreparedModel,
    instance: &ModelInstanceNode,
    parent: Option<Entity>,
    source: Option<MarkerSource>,
) -> Vec<Entity> {
    let layer = instance
        .resolve_view_layer(crate::view_layer_names(world), "model")
        .expect("the prepared model view layer is valid");
    let nodes = model_placement_nodes(prepared, instance, layer);
    let mut spawned = Vec::with_capacity(nodes.len());
    let mut skins = Vec::new();
    let mut bone_names = HashSet::new();
    for node in nodes {
        let parent = node.parent_index.map(|index| spawned[index]).or(parent);
        let entity = world.spawn();
        if let Some(&model_root) = spawned.first() {
            let bone_name = if node.source_node {
                node.name.clone()
            } else {
                None
            };
            let first_name_match = bone_name
                .as_ref()
                .is_some_and(|name| bone_names.insert(name.clone()));
            world.insert_component(
                entity,
                ImportedModelNode {
                    model_root,
                    bone_name,
                    first_name_match,
                },
            );
        }
        if let Some(name) = node.name {
            world.insert_component(entity, Name(name));
        }
        if let Some(tag) = node.tag {
            world.insert_component(entity, Tag(tag));
        }
        world.insert_component(entity, node.transform);
        if let Some(path) = node.animation_path {
            world.insert_component(
                entity,
                AnimationTarget {
                    animator: spawned[0],
                    path,
                    rest: node.transform,
                },
            );
        }
        if let Some(mesh) = node.mesh {
            world.insert_component(entity, mesh);
        }
        if let Some(layer) = node.view_layer {
            world.insert_component(entity, layer);
        }
        if let Some(skin) = node.skin {
            skins.push((entity, skin));
        }
        if let Some(parent) = parent {
            set_parent(world, entity, Some(parent), KeepTransform::Local)
                .expect("a new entity under a live parent cannot fail");
        }
        spawned.push(entity);
    }
    for (entity, skin) in skins {
        let joints = skin
            .joint_indices
            .iter()
            .map(|&index| spawned[index])
            .collect();
        world.insert_component(
            entity,
            SkinnedMesh3D::new(skin.handle, spawned[0], joints, skin.binding),
        );
    }
    if let Some(rig) = &instance.physics_rig {
        world.insert_component(
            spawned[0],
            PhysicsRig {
                file: rig.clone(),
                source: source.clone(),
            },
        );
    }
    if prepared.animated() {
        world.insert_component(spawned[0], Animator::new(instance.model.clone()));
        world.insert_component(
            spawned[0],
            AnimatorMarkers::from_file(instance.animator.as_ref(), &instance.model, source),
        );
    }
    world.insert_component(
        spawned[0],
        ModelInstance {
            path: instance.model.clone(),
            view_layer: layer,
        },
    );
    if instance.hidden {
        world.insert_component(spawned[0], crate::Hidden);
    }
    spawned
}
