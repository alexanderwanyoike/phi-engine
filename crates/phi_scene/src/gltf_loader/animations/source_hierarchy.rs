use std::collections::BTreeSet;

use crate::BonePathId;

use super::TargetPath;
use crate::gltf_loader::tree::node_name;

struct SourceNode {
    name: String,
    parents: Vec<usize>,
}

/// Some animation-only files do not declare a scene. Their parentless nodes
/// provide the root names without inventing a scene or changing model placement.
pub(in crate::gltf_loader) struct SourceHierarchy {
    nodes: Vec<SourceNode>,
}

impl SourceHierarchy {
    pub(in crate::gltf_loader) fn new(file: &gltf::Gltf) -> Self {
        let mut nodes: Vec<_> = file
            .nodes()
            .map(|node| SourceNode {
                name: node_name(&node),
                parents: Vec::new(),
            })
            .collect();
        for node in file.nodes() {
            for child in node.children() {
                nodes[child.index()].parents.push(node.index());
            }
        }
        Self { nodes }
    }

    pub(in crate::gltf_loader) fn name(&self, index: usize) -> &str {
        &self.nodes[index].name
    }

    pub(in crate::gltf_loader) fn path_indices(&self, source: usize) -> Result<Vec<usize>, String> {
        let mut index = source;
        let mut path = Vec::new();
        let mut seen = BTreeSet::new();
        loop {
            if !seen.insert(index) {
                return Err(format!("Node{source} has a cycle in its name path"));
            }
            path.push(index);
            match self.nodes[index].parents.as_slice() {
                [] => break,
                [parent] => index = *parent,
                _ => {
                    return Err(format!(
                        "Node{source} has more than one parent in its name path"
                    ))
                }
            }
        }
        path.reverse();
        Ok(path)
    }

    pub(super) fn path(&self, source: usize) -> Result<TargetPath, String> {
        let indices = self.path_indices(source)?;
        let names: Vec<_> = indices.iter().map(|&index| self.name(index)).collect();
        Ok(TargetPath {
            id: BonePathId::from_names(names.iter().copied()),
            name: names.join("/"),
            ambiguous: false,
        })
    }
}
