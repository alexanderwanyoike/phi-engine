use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{value::RawValue, Value};
use thiserror::Error;

use crate::{EntityNode, PrefabInstanceNode};

/// One entry in a scene tree. The prefab key selects an instance.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum SceneNode {
    Entity(Box<EntityNode>),
    Prefab(PrefabInstanceNode),
}

impl SceneNode {
    pub fn as_entity(&self) -> Option<&EntityNode> {
        match self {
            Self::Entity(entity) => Some(entity),
            Self::Prefab(_) => None,
        }
    }

    pub(crate) fn read_json(value: Value, path: &str) -> Result<Self, NodeJsonError> {
        if value.get("prefab").is_some() {
            return read_at(value, path).map(Self::Prefab);
        }
        let entity: EntityNode<Value> = read_at(value, path)?;
        entity
            .try_map_children(|index, child| {
                Self::read_json(child, &field_path(path, &format!("children[{index}]")))
            })
            .map(Box::new)
            .map(Self::Entity)
    }

    pub(crate) fn read_prefab_entity(
        raw: &RawValue,
        path: &str,
    ) -> Result<EntityNode, NodeJsonError> {
        let mut json = serde_json::Deserializer::from_str(raw.get());
        let entity: EntityNode<Box<RawValue>> = read_at(&mut json, path)?;
        entity.try_map_children(|index, child| {
            Self::read_prefab_entity(&child, &field_path(path, &format!("children[{index}]")))
                .map(Box::new)
                .map(Self::Entity)
        })
    }
}

impl<'de> Deserialize<'de> for SceneNode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::read_json(Value::deserialize(deserializer)?, "").map_err(D::Error::custom)
    }
}

impl From<EntityNode> for SceneNode {
    fn from(entity: EntityNode) -> Self {
        Self::Entity(Box::new(entity))
    }
}

#[derive(Debug, Error)]
#[error("{path}: {source}")]
pub(crate) struct NodeJsonError {
    path: String,
    source: serde_json::Error,
}

pub(crate) fn read_at<'de, T: Deserialize<'de>>(
    value: impl Deserializer<'de, Error = serde_json::Error>,
    prefix: &str,
) -> Result<T, NodeJsonError> {
    serde_path_to_error::deserialize(value).map_err(|error| NodeJsonError {
        path: field_path(prefix, &error.path().to_string()),
        source: error.into_inner(),
    })
}

fn field_path(prefix: &str, field: &str) -> String {
    if prefix.is_empty() {
        field.to_owned()
    } else if field == "." {
        prefix.to_owned()
    } else if field.starts_with('[') {
        format!("{prefix}{field}")
    } else {
        format!("{prefix}.{field}")
    }
}
