use std::sync::Arc;

use phi_asset::Handle;
use phi_core::Transform3D;

use crate::{
    prepared_models::PreparedModel, BonePathId, Mesh3D, ModelInstanceNode, Skin, ViewLayer,
};

pub(crate) struct ModelPlacementNode {
    pub parent_index: Option<usize>,
    pub source_node: bool,
    pub name: Option<String>,
    pub tag: Option<String>,
    pub transform: Transform3D,
    pub mesh: Option<Mesh3D>,
    pub view_layer: Option<ViewLayer>,
    pub skin: Option<ModelPlacementSkin>,
    pub animation_path: Option<BonePathId>,
}

pub(crate) struct ModelPlacementSkin {
    pub handle: Handle<Skin>,
    pub joint_indices: Vec<usize>,
    pub binding: Arc<Skin>,
}

/// The index of the bone with this name: the first imported node with the name in depth-first
/// order. A glTF file can give two nodes one name.
pub(crate) fn first_bone(nodes: &[ModelPlacementNode], name: &str) -> Option<usize> {
    nodes
        .iter()
        .position(|node| node.source_node && node.name.as_deref() == Some(name))
}

pub(crate) fn model_placement_nodes(
    prepared: &PreparedModel,
    instance: &ModelInstanceNode,
    layer: Option<ViewLayer>,
) -> Vec<ModelPlacementNode> {
    let transform = instance
        .transform3d
        .unwrap_or_default()
        .apply(Transform3D::default());
    let mut expanded = vec![ModelPlacementNode {
        parent_index: None,
        source_node: false,
        name: instance.name.clone(),
        tag: instance.tag.clone(),
        transform,
        mesh: None,
        view_layer: None,
        skin: None,
        animation_path: None,
    }];
    let mut indices = Vec::new();
    let mut skin_bindings = Vec::new();
    let visible_mesh = |mut mesh: Mesh3D| {
        mesh.visible = !instance.hidden;
        mesh
    };
    for (node, primitives) in prepared.nodes() {
        let parent_index = node.parent.map_or(0, |index| indices[index]);
        let index = expanded.len();
        indices.push(index);
        expanded.push(ModelPlacementNode {
            parent_index: Some(parent_index),
            source_node: true,
            name: Some(node.name.clone()),
            tag: None,
            transform: node.transform,
            mesh: match primitives {
                [mesh] => Some(visible_mesh(*mesh)),
                _ => None,
            },
            view_layer: if primitives.len() == 1 { layer } else { None },
            skin: None,
            animation_path: prepared.animated().then_some(node.bone_path),
        });
        if let Some(skin) = node.skin.filter(|_| primitives.len() == 1) {
            skin_bindings.push((index, skin));
        }
        if primitives.len() > 1 {
            for (primitive, &mesh) in primitives.iter().enumerate() {
                if let Some(skin) = node.skin {
                    skin_bindings.push((expanded.len(), skin));
                }
                expanded.push(ModelPlacementNode {
                    parent_index: Some(index),
                    source_node: false,
                    name: Some(format!("{}.primitive{primitive}", node.name)),
                    tag: None,
                    transform: Transform3D::default(),
                    mesh: Some(visible_mesh(mesh)),
                    view_layer: layer,
                    skin: None,
                    animation_path: None,
                });
            }
        }
    }
    for (placement_index, skin_index) in skin_bindings {
        let (handle, binding) = prepared.skin(skin_index);
        expanded[placement_index].skin = Some(ModelPlacementSkin {
            handle,
            joint_indices: binding.joints.iter().map(|&index| indices[index]).collect(),
            binding: binding.clone(),
        });
    }
    expanded
}
