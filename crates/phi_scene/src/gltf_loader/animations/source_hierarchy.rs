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
pub(super) struct SourceHierarchy {
    nodes: Vec<SourceNode>,
}

impl SourceHierarchy {
    pub(super) fn new(file: &gltf::Gltf) -> Self {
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

    pub(super) fn path(&self, source: usize) -> Result<TargetPath, String> {
        let mut index = source;
        let mut names = Vec::new();
        let mut seen = BTreeSet::new();
        loop {
            if !seen.insert(index) {
                return Err(format!("Node{source} has a cycle in its name path"));
            }
            let node = &self.nodes[index];
            names.push(node.name.as_str());
            match node.parents.as_slice() {
                [] => break,
                [parent] => index = *parent,
                _ => {
                    return Err(format!(
                        "Node{source} has more than one parent in its name path"
                    ))
                }
            }
        }
        names.reverse();
        Ok(TargetPath {
            id: BonePathId::from_names(names.iter().copied()),
            name: names.join("/"),
            ambiguous: false,
        })
    }
}
