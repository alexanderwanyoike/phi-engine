use std::{convert::Infallible, fmt};

use serde::de::{value::MapAccessDeserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_json::Value;

use crate::scene_node::read_at;
use crate::scene_upgrade::SCENE_VERSION;
use crate::{EntityNode, SceneNode};

const FIRST_PREFAB_VERSION: u32 = 4;

/// A project prefab stores one entity tree, like a Godot PackedScene.
#[derive(Debug, Clone, Serialize)]
pub struct PrefabDocument {
    pub version: u32,
    root: EntityNode,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PrefabInput {
    version: u32,
    root: Box<RawValue>,
}

#[derive(Deserialize)]
#[serde(transparent)]
struct PrefabEntity(EntityNode<PrefabEntity>);

impl PrefabEntity {
    fn into_scene_entity(self) -> EntityNode {
        self.0
            .try_map_children(|_, child| {
                Ok::<_, Infallible>(SceneNode::from(child.into_scene_entity()))
            })
            .unwrap_or_else(|never| match never {})
    }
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
        // One typed parse keeps the depth limit and reports duplicate fields in the tree.
        let mut json = serde_json::Deserializer::from_str(root.get());
        let root: PrefabEntity = read_at(&mut json, "root").map_err(|error| {
            if let Some(path) = serde_json::from_str(root.get())
                .ok()
                .and_then(|value| prefab_reference_path(&value))
            {
                return D::Error::custom(format!(
                    "{path}: Prefabs inside prefabs are not in this version"
                ));
            }
            D::Error::custom(error)
        })?;
        Ok(Self {
            version,
            root: root.into_scene_entity(),
        })
    }
}

fn prefab_reference_path(root: &Value) -> Option<String> {
    let mut nodes = vec![(root, "root".to_owned())];
    while let Some((node, path)) = nodes.pop() {
        if node.get("prefab").is_some() {
            return Some(format!("{path}.prefab"));
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            nodes.extend(
                children
                    .iter()
                    .enumerate()
                    .rev()
                    .map(|(index, child)| (child, format!("{path}.children[{index}]"))),
            );
        }
    }
    None
}

/// An entity in depth-first order and the index of its parent in the same list.
#[derive(Debug, Clone, Copy)]
pub struct PrefabNode<'a> {
    pub parent_index: Option<usize>,
    pub entity: &'a EntityNode,
}

impl PrefabDocument {
    pub fn root(&self) -> &EntityNode {
        &self.root
    }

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
            pending.extend(entity.children.iter().rev().map(|child| {
                let child = child.as_entity().expect("a prefab holds only entity nodes");
                (child, Some(index))
            }));
        }
        nodes
    }
}
