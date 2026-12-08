use std::collections::BTreeSet;

use phi_asset::{AssetError, AssetPath};

use crate::{Model, ModelNode, ModelPrimitive};

use super::{invalid, mesh_label};

pub(super) fn read(scene: gltf::Scene<'_>, path: &AssetPath) -> Result<Model, AssetError> {
    let mut nodes = Vec::new();
    let mut visited = BTreeSet::new();
    let mut pending: Vec<_> = scene.nodes().map(|node| (node, None)).collect();
    pending.reverse();
    while let Some((node, parent)) = pending.pop() {
        if !visited.insert(node.index()) {
            return Err(invalid(
                path,
                format!("Node{} has more than one parent or a cycle", node.index()),
            ));
        }
        let transform = super::node_transform::read(node.transform())
            .map_err(|reason| invalid(path, format!("Node{}: {reason}", node.index())))?;
        let primitives = match node.mesh() {
            Some(mesh) => mesh
                .primitives()
                .map(|primitive| {
                    let mesh = path
                        .with_label(&mesh_label(mesh.index(), primitive.index()))
                        .map_err(|error| invalid(path, error))?;
                    let material = primitive
                        .material()
                        .index()
                        .map(|index| path.with_label(&format!("Material{index}")))
                        .transpose()
                        .map_err(|error| invalid(path, error))?;
                    Ok(ModelPrimitive { mesh, material })
                })
                .collect::<Result<_, AssetError>>()?,
            None => Vec::new(),
        };
        let index = nodes.len();
        let mut children: Vec<_> = node.children().map(|child| (child, Some(index))).collect();
        children.reverse();
        pending.extend(children);
        nodes.push(ModelNode {
            name: node
                .name()
                .map(str::to_owned)
                .unwrap_or_else(|| format!("Node{}", node.index())),
            transform,
            parent,
            primitives,
        });
    }
    Ok(Model { nodes })
}
