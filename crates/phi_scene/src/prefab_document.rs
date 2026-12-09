use std::fmt;

use serde::de::{value::MapAccessDeserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_json::Value;

use crate::scene_upgrade::SCENE_VERSION;
use crate::EntityNode;

const FIRST_PREFAB_VERSION: u32 = 4;

/// A project prefab stores one entity tree, like a Godot PackedScene.
#[derive(Debug, Clone, Serialize)]
pub struct PrefabDocument {
    pub version: u32,
    pub root: EntityNode,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PrefabInput {
    version: u32,
    root: Box<RawValue>,
}

struct PrefabObject;

impl<'de> Visitor<'de> for PrefabObject {
    type Value = PrefabInput;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a prefab object with a version and a root")
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<PrefabInput, M::Error> {
        PrefabInput::deserialize(MapAccessDeserializer::new(map))
    }
}

impl<'de> Deserialize<'de> for PrefabDocument {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let PrefabInput { version, root } = deserializer.deserialize_map(PrefabObject)?;
        if version < FIRST_PREFAB_VERSION {
            return Err(D::Error::custom(format!(
                "the prefab has version {version}, but prefab files start at version {FIRST_PREFAB_VERSION}"
            )));
        }
        if version > SCENE_VERSION {
            return Err(D::Error::custom(format!(
                "the prefab has version {version}, but this version of Phi reads prefabs up to version {SCENE_VERSION}"
            )));
        }
        // The typed parser can report duplicate fields if it reads the original JSON.
        let json = root.get();
        let mut deserializer = serde_json::Deserializer::from_str(json);
        let root = serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
            if serde_json::from_str(json).is_ok_and(|value| has_prefab_reference(&value)) {
                return D::Error::custom("Prefabs inside prefabs are not in this version");
            }
            let path = error.path();
            let source = error.inner();
            if path.iter().next().is_none() {
                D::Error::custom(format!("root: {source}"))
            } else {
                D::Error::custom(format!("root.{path}: {source}"))
            }
        })?;
        Ok(Self { version, root })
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
