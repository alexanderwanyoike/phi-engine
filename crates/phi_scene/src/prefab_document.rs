use serde::{Deserialize, Serialize};

use crate::EntityNode;

/// A project prefab stores one entity tree, like a Godot PackedScene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabDocument {
    pub version: u32,
    pub root: EntityNode,
}

/// An entity in depth-first order and the index of its parent in the same list.
#[derive(Debug, Clone, Copy)]
pub struct PrefabNode<'a> {
    pub parent_index: Option<usize>,
    pub entity: &'a EntityNode,
}

impl PrefabDocument {
    /// Lists the nodes in depth-first order, with each parent before its children.
    #[must_use]
    pub fn nodes(&self) -> Vec<PrefabNode<'_>> {
        let mut nodes = Vec::new();
        let mut pending = vec![(&self.root, None)];
        while let Some((entity, parent_index)) = pending.pop() {
            let index = nodes.len();
            nodes.push(PrefabNode {
                parent_index,
                entity,
            });
            pending.extend(
                entity
                    .children
                    .iter()
                    .rev()
                    .map(|child| (child, Some(index))),
            );
        }
        nodes
    }
}
