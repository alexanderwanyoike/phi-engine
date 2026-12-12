use std::collections::BTreeSet;

/// The name of a glTF node, with `Node` and its index for a node with no name.
pub(crate) fn node_name(index: usize, name: Option<&str>) -> String {
    name.map_or_else(|| format!("Node{index}"), str::to_owned)
}

use crate::gltf_clip_names::{read_root, GltfClipNamesError};

/// The node names that a layer can use as bones, each non-empty name one time, in depth-first
/// order from the default scene. A node with no name gets the name that the model loader gives
/// it. `None` if the model has no skin and no clip, because then it gets no Animator.
///
/// # Errors
/// Returns an error for invalid GLB framing or glTF JSON, or for a node tree that is not a tree.
pub fn gltf_bone_names(bytes: &[u8]) -> Result<Option<Vec<String>>, GltfClipNamesError> {
    let root = read_root(bytes)?;
    if root.skins.is_empty() && root.animations.is_empty() {
        return Ok(None);
    }
    let scene = root.scene.map_or(0, |index| index.value());
    let Some(scene) = root.scenes.get(scene) else {
        return Ok(Some(Vec::new()));
    };
    let mut names = Vec::new();
    let mut seen = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut pending: Vec<usize> = scene.nodes.iter().rev().map(|node| node.value()).collect();
    while let Some(index) = pending.pop() {
        if !visited.insert(index) {
            return Err(GltfClipNamesError::NodeTree(index));
        }
        let node = root
            .nodes
            .get(index)
            .ok_or(GltfClipNamesError::NodeTree(index))?;
        let name = node_name(index, node.name.as_deref());
        if !name.is_empty() && seen.insert(name.clone()) {
            names.push(name);
        }
        if let Some(children) = &node.children {
            pending.extend(children.iter().rev().map(|child| child.value()));
        }
    }
    Ok(Some(names))
}
