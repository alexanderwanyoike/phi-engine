use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::scene_upgrade::SCENE_VERSION;
use crate::EntityNode;

/// A project prefab stores one entity tree, like a Godot PackedScene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct PrefabDocument {
    pub version: u32,
    pub root: EntityNode,
}

impl Serialize for PrefabDocument {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for PrefabDocument {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let prefab = Value::deserialize(deserializer)?;
        if let Some(version) = prefab
            .get("version")
            .and_then(Value::as_u64)
            .filter(|&version| version != u64::from(SCENE_VERSION))
        {
            return Err(D::Error::custom(format!(
                "the prefab has version {version}, but this version of Phi reads prefabs with version {SCENE_VERSION}"
            )));
        }
        if prefab.get("root").is_some_and(has_prefab_reference) {
            return Err(D::Error::custom(
                "Prefabs inside prefabs are not in this version",
            ));
        }
        let mut track = serde_path_to_error::Track::new();
        Self::deserialize(serde_path_to_error::Deserializer::new(prefab, &mut track))
            .map_err(|error| D::Error::custom(serde_path_to_error::Error::new(track.path(), error)))
    }
}

fn has_prefab_reference(root: &Value) -> bool {
    let mut nodes = vec![root];
    while let Some(node) = nodes.pop() {
        if node.get("prefab").is_some() {
            return true;
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            nodes.extend(children);
        }
    }
    false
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
