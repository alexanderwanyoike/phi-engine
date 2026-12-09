use std::{collections::BTreeSet, fmt};

use phi_asset::AssetPath;

use serde::de::{value::MapAccessDeserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{value::RawValue, Value};

use crate::scene_node::read_at;
use crate::scene_upgrade::SCENE_VERSION;
use crate::{EntityNode, ModelInstanceNode, SceneNode};

const FIRST_PREFAB_VERSION: u32 = 4;

/// A project prefab stores one tree, like a Godot PackedScene.
#[derive(Debug, Clone, Serialize)]
pub struct PrefabDocument {
    pub version: u32,
    root: SceneNode,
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
        // The first parse checks the nesting limit and selects node types. The typed
        // parse of each raw node still reports duplicate fields.
        let value: Value = serde_json::from_str(root.get()).map_err(D::Error::custom)?;
        let root = read_node(&root, &value, "root").map_err(D::Error::custom)?;
        Ok(Self { version, root })
    }
}

fn read_node(raw: &RawValue, value: &Value, path: &str) -> Result<SceneNode, String> {
    if value.get("prefab").is_some() {
        return Err(format!(
            "{path}.prefab: Prefabs inside prefabs are not in this version"
        ));
    }
    let mut json = serde_json::Deserializer::from_str(raw.get());
    if value.get("model").is_some() {
        return read_at(&mut json, path)
            .map(SceneNode::Model)
            .map_err(|error| error.to_string());
    }
    let entity: EntityNode<Box<RawValue>> =
        read_at(&mut json, path).map_err(|error| error.to_string())?;
    let children = value
        .get("children")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    entity
        .try_map_children(|index, child| {
            let path = format!("{path}.children[{index}]");
            read_node(&child, &children[index], &path)
        })
        .map(SceneNode::Entity)
}

/// A node in depth-first order and the index of its parent in the same list.
#[derive(Debug, Clone, Copy)]
pub struct PrefabNode<'a> {
    pub parent_index: Option<usize>,
    pub node: &'a SceneNode,
}

impl PrefabDocument {
    pub fn asset_paths(&self) -> BTreeSet<AssetPath> {
        let mut paths = BTreeSet::new();
        for node in self.nodes() {
            match node.node {
                SceneNode::Entity(entity) => paths.extend(entity.asset_paths()),
                SceneNode::Model(model) => {
                    paths.insert(model.model.asset_path().clone());
                }
                SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
            }
        }
        paths
    }

    pub fn root(&self) -> &SceneNode {
        &self.root
    }

    pub(crate) fn model_instances(&self) -> Vec<&ModelInstanceNode> {
        SceneNode::model_instances(std::slice::from_ref(&self.root))
    }

    /// Lists the nodes in depth-first order, with each parent before its children.
    #[must_use]
    pub fn nodes(&self) -> Vec<PrefabNode<'_>> {
        let mut nodes = Vec::new();
        let mut pending = vec![(&self.root, None)];
        while let Some((node, parent_index)) = pending.pop() {
            let index = nodes.len();
            nodes.push(PrefabNode { parent_index, node });
            if let SceneNode::Entity(entity) = node {
                pending.extend(
                    entity
                        .children
                        .iter()
                        .rev()
                        .map(|child| (child, Some(index))),
                );
            }
        }
        nodes
    }
}
