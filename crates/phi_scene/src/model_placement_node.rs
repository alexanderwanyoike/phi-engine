use phi_core::Transform3D;

use crate::{prepared_models::PreparedModel, Mesh3D, ModelInstanceNode};

pub(crate) struct ModelPlacementNode {
    pub parent_index: Option<usize>,
    pub name: Option<String>,
    pub tag: Option<String>,
    pub transform: Transform3D,
    pub mesh: Option<Mesh3D>,
}

pub(crate) fn model_placement_nodes(
    prepared: &PreparedModel,
    instance: &ModelInstanceNode,
) -> Vec<ModelPlacementNode> {
    let transform = instance
        .transform3d
        .unwrap_or_default()
        .apply(Transform3D::default());
    let mut expanded = vec![ModelPlacementNode {
        parent_index: None,
        name: instance.name.clone(),
        tag: instance.tag.clone(),
        transform,
        mesh: None,
    }];
    let mut indices = Vec::new();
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
            name: Some(node.name.clone()),
            tag: None,
            transform: node.transform,
            mesh: match primitives {
                [mesh] => Some(visible_mesh(*mesh)),
                _ => None,
            },
        });
        if primitives.len() > 1 {
            for (primitive, &mesh) in primitives.iter().enumerate() {
                expanded.push(ModelPlacementNode {
                    parent_index: Some(index),
                    name: Some(format!("{}.primitive{primitive}", node.name)),
                    tag: None,
                    transform: Transform3D::default(),
                    mesh: Some(visible_mesh(mesh)),
                });
            }
        }
    }
    expanded
}
