use phi_asset::{AssetServer, LoadState};
use phi_core::World;

use crate::model_placement_node::{first_bone, model_placement_nodes, ModelPlacementNode};
use crate::prepared_attachments::PreparedAttachments;
use crate::prepared_models::PreparedModels;
use crate::{
    AnimatorState, BonePathId, ClothEnabled, EntityNode, ModelPath, PhysicsRigFile, PrefabDocument,
    PrefabRig, PrefabRigPart, SceneError, SceneNode,
};

/// The expanded index and the bone of each part of one rig, in the order of the rig file.
type RigNodes<'a> = Vec<(usize, &'a str)>;

/// One entity of the prefab, after all ready model nodes have been expanded.
pub struct ExpandedPrefabNode {
    pub parent_index: Option<usize>,
    pub entity: EntityNode,
    pub animator: Option<AnimatorState>,
    pub animator_targets: Vec<BonePathId>,
    /// The rig of a model node with a `physics_rig`.
    pub rig: Option<PrefabRig>,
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
    /// Returns an error if a model or one of its primitives is not ready, or an attachment
    /// reference is invalid.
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
        let attachments = PreparedAttachments::for_prefab(self.root(), &models)?;
        let mut expanded = Vec::new();
        let mut indices = Vec::new();
        let mut parts = Vec::new();
        for node in self.nodes() {
            let parent_index = node.parent_index.map(|index| indices[index]);
            let start = expanded.len();
            indices.push(start);
            match node.node {
                SceneNode::Entity(entity) => {
                    expanded.push(ExpandedPrefabNode {
                        parent_index,
                        entity: flat_entity(entity),
                        animator: None,
                        animator_targets: Vec::new(),
                        rig: None,
                    });
                }
                SceneNode::Model(instance) => {
                    let prepared = models.get(&instance.model);
                    let layer =
                        instance.resolve_view_layer(crate::view_layer_names(world), "model")?;
                    let nodes = model_placement_nodes(prepared, instance, layer);
                    if let Some(rig) = &instance.physics_rig {
                        // An unknown bone gives its error when a script spawns the prefab.
                        parts.extend(rig.parts.iter().filter_map(|part| {
                            let bone = first_bone(&nodes, &part.bone)?;
                            Some((start, &instance.model, start + bone, rig, part))
                        }));
                    }
                    for node in nodes {
                        let root = node.parent_index.is_none();
                        expanded.push(ExpandedPrefabNode {
                            parent_index: node
                                .parent_index
                                .map(|index| start + index)
                                .or(parent_index),
                            entity: model_entity(node, world)?,
                            animator: (root && prepared.animated())
                                .then(|| AnimatorState::idle(&instance.model)),
                            animator_targets: if root && prepared.animated() {
                                prepared.nodes().map(|(node, _)| node.bone_path).collect()
                            } else {
                                Vec::new()
                            },
                            rig: None,
                        });
                    }
                }
                SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
            }
        }
        for &(_, _, index, rig, part) in &parts {
            let entity = &mut expanded[index].entity;
            entity.body = Some(rig.part_body());
            entity.collider3d = Some(rig.part_collider(part));
            entity.joint = part.joint.clone();
        }
        let (mut expanded, new_index) = attach_expanded(expanded, &attachments, &indices);
        let mut rigs: Vec<(usize, &ModelPath, &PhysicsRigFile, RigNodes)> = Vec::new();
        for (model, path, part, rig_file, file) in parts {
            let (model, part) = (new_index[model], new_index[part]);
            match rigs.iter_mut().find(|(found, _, _, _)| *found == model) {
                Some((_, _, _, rig)) => rig.push((part, &file.bone)),
                None => rigs.push((model, path, rig_file, vec![(part, &file.bone)])),
            }
        }
        let cloth_on = world.get_resource::<ClothEnabled>().is_some();
        for (model, path, rig_file, rig) in rigs {
            let parts = rig
                .iter()
                .map(|&(node, bone)| PrefabRigPart {
                    node,
                    bone: bone.to_owned(),
                    above: part_above(&expanded, &rig, node, model),
                })
                .collect();
            let cloth = cloth_on.then(|| {
                rig_file
                    .cloth
                    .iter()
                    .map(|piece| piece.name.clone())
                    .collect()
            });
            expanded[model].rig = Some(PrefabRig {
                model: path.clone(),
                parts,
                cloth,
            });
        }
        Ok(expanded)
    }
}

fn model_entity(node: ModelPlacementNode, world: &World) -> Result<EntityNode, SceneError> {
    Ok(EntityNode {
        name: node.name,
        tag: node.tag,
        transform3d: Some(node.transform),
        mesh3d: node.mesh.map(|mesh| mesh.to_file(world)).transpose()?,
        view_layer: node
            .view_layer
            .map(|layer| {
                crate::view_layer_names(world)
                    .name(layer)
                    .map(str::to_owned)
            })
            .transpose()?,
        ..EntityNode::default()
    })
}

fn flat_entity(entity: &EntityNode) -> EntityNode {
    EntityNode {
        name: entity.name.clone(),
        tag: entity.tag.clone(),
        view_layer: entity.view_layer.clone(),
        transform2d: entity.transform2d,
        texture_camera2d: entity.texture_camera2d.clone(),
        sprite2d: entity.sprite2d.clone(),
        transform3d: entity.transform3d,
        texture_camera3d: entity.texture_camera3d.clone(),
        bone_attachment: entity.bone_attachment.clone(),
        mesh3d: entity.mesh3d.clone(),
        not_shadow_caster: entity.not_shadow_caster,
        not_shadow_receiver: entity.not_shadow_receiver,
        point_light: entity.point_light.clone(),
        spot_light: entity.spot_light.clone(),
        body: entity.body,
        collider2d: entity.collider2d.clone(),
        collider3d: entity.collider3d.clone(),
        character_body: entity.character_body,
        joint: entity.joint.clone(),
        particles: entity.particles.clone(),
        scripts: entity.scripts.clone(),
        children: Vec::new(),
    }
}

/// The index in `rig` of the nearest part above the node `part`, below the node `model`.
fn part_above(
    nodes: &[ExpandedPrefabNode],
    rig: &[(usize, &str)],
    part: usize,
    model: usize,
) -> Option<usize> {
    let mut node = nodes[part].parent_index?;
    while node != model {
        if let Some(index) = rig.iter().position(|&(found, _)| found == node) {
            return Some(index);
        }
        node = nodes[node].parent_index?;
    }
    None
}

/// Gives the nodes in their final order, and the new index of each old index.
fn attach_expanded(
    mut nodes: Vec<ExpandedPrefabNode>,
    attachments: &PreparedAttachments,
    starts: &[usize],
) -> (Vec<ExpandedPrefabNode>, Vec<usize>) {
    let pairs: Vec<_> = attachments.expanded_pairs(starts).collect();
    if pairs.is_empty() {
        let identity = (0..nodes.len()).collect();
        return (nodes, identity);
    }
    let mut children = vec![Vec::new(); nodes.len()];
    for (index, node) in nodes.iter().enumerate() {
        if let Some(parent) = node.parent_index {
            children[parent].push(index);
        }
    }
    for (mount, bone) in pairs {
        let old_parent = nodes[mount]
            .parent_index
            .expect("a mount in a prefab has a parent");
        children[old_parent].retain(|&index| index != mount);
        children[bone].push(mount);
        nodes[mount].parent_index = Some(bone);
        nodes[mount]
            .entity
            .transform3d
            .get_or_insert_with(Default::default);
    }

    // Use the final child order so the script mirror and native descendants share IDs.
    let mut old_nodes: Vec<_> = nodes.into_iter().map(Some).collect();
    let mut ordered = Vec::with_capacity(old_nodes.len());
    let mut new_index = vec![0; old_nodes.len()];
    let mut pending = vec![(0, None)];
    while let Some((index, parent)) = pending.pop() {
        let mut node = old_nodes[index]
            .take()
            .expect("each expanded entity has one parent");
        node.parent_index = parent;
        new_index[index] = ordered.len();
        let parent_index = Some(ordered.len());
        pending.extend(
            children[index]
                .iter()
                .rev()
                .map(|&child| (child, parent_index)),
        );
        ordered.push(node);
    }
    (ordered, new_index)
}
