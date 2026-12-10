use phi_asset::{AssetServer, LoadState};
use phi_core::World;

use crate::model_placement_node::{model_placement_nodes, ModelPlacementNode};
use crate::prepared_models::PreparedModels;
use crate::{
    AnimatorState, BonePathId, EntityNode, ModelPath, PrefabDocument, SceneError, SceneNode,
};

/// One entity of the prefab, after all ready model nodes have been expanded.
pub struct ExpandedPrefabNode {
    pub parent_index: Option<usize>,
    pub entity: EntityNode,
    pub model: Option<ModelPath>,
    pub animator: Option<AnimatorState>,
    pub animator_targets: Vec<BonePathId>,
}

impl PrefabDocument {
    /// Gives the ready model versions in instance order. Gives no value while a model is unready.
    pub fn ready_model_versions(&self, world: &World) -> Option<Vec<u32>> {
        let server = world.get_resource::<AssetServer>();
        self.model_instances()
            .iter()
            .map(|instance| {
                server.and_then(|server| server.ready_version(instance.model.asset_path()))
            })
            .collect()
    }

    /// Lists the expanded entities in the order that prefab placement uses.
    /// # Errors
    /// Returns an error if a model or one of its primitives is not ready.
    pub fn expanded_nodes(&self, world: &mut World) -> Result<Vec<ExpandedPrefabNode>, SceneError> {
        let instances = self.model_instances();
        let server = world.get_resource::<AssetServer>();
        for instance in &instances {
            if server.and_then(|server| server.state(instance.model.asset_path()))
                != Some(&LoadState::Ready)
            {
                return Err(SceneError::AssetNotReady(instance.model.to_string()));
            }
        }
        let models = PreparedModels::new(world, instances)?;
        let mut expanded = Vec::new();
        let mut indices = Vec::new();
        for node in self.nodes() {
            let parent_index = node.parent_index.map(|index| indices[index]);
            let start = expanded.len();
            indices.push(start);
            match node.node {
                SceneNode::Entity(entity) => {
                    expanded.push(ExpandedPrefabNode {
                        parent_index,
                        entity: flat_entity(entity),
                        model: None,
                        animator: None,
                        animator_targets: Vec::new(),
                    });
                }
                SceneNode::Model(instance) => {
                    let prepared = models.get(&instance.model);
                    for node in model_placement_nodes(prepared, instance) {
                        let root = node.parent_index.is_none();
                        expanded.push(ExpandedPrefabNode {
                            parent_index: node
                                .parent_index
                                .map(|index| start + index)
                                .or(parent_index),
                            entity: model_entity(node, world)?,
                            model: root.then(|| instance.model.clone()),
                            animator: (root && prepared.animated())
                                .then(|| AnimatorState::idle(&instance.model)),
                            animator_targets: if root && prepared.animated() {
                                prepared.nodes().map(|(node, _)| node.bone_path).collect()
                            } else {
                                Vec::new()
                            },
                        });
                    }
                }
                SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
            }
        }
        Ok(expanded)
    }
}

fn model_entity(node: ModelPlacementNode, world: &World) -> Result<EntityNode, SceneError> {
    Ok(EntityNode {
        name: node.name,
        tag: node.tag,
        transform2d: None,
        sprite2d: None,
        transform3d: Some(node.transform),
        mesh3d: node.mesh.map(|mesh| mesh.to_file(world)).transpose()?,
        not_shadow_caster: false,
        not_shadow_receiver: false,
        point_light: None,
        spot_light: None,
        body: None,
        collider2d: None,
        collider3d: None,
        character_body: None,
        scripts: Vec::new(),
        children: Vec::new(),
    })
}

fn flat_entity(entity: &EntityNode) -> EntityNode {
    EntityNode {
        name: entity.name.clone(),
        tag: entity.tag.clone(),
        transform2d: entity.transform2d,
        sprite2d: entity.sprite2d.clone(),
        transform3d: entity.transform3d,
        mesh3d: entity.mesh3d.clone(),
        not_shadow_caster: entity.not_shadow_caster,
        not_shadow_receiver: entity.not_shadow_receiver,
        point_light: entity.point_light,
        spot_light: entity.spot_light,
        body: entity.body,
        collider2d: entity.collider2d.clone(),
        collider3d: entity.collider3d.clone(),
        character_body: entity.character_body,
        scripts: entity.scripts.clone(),
        children: Vec::new(),
    }
}
