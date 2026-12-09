use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::script_props::{check_entity_props, check_prefab_instance_props, ScriptPropError};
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
            let instance = read_at(value, path)?;
            check_prefab_instance_props(&instance, path)?;
            return Ok(Self::Prefab(instance));
        }
        let entity: EntityNode<Value> = read_at(value, path)?;
        check_entity_props(&entity, path)?;
        entity
            .try_map_children(|index, child| {
                Self::read_json(child, &field_path(path, &format!("children[{index}]")))
            })
            .map(Self::from)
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
pub(crate) enum NodeJsonError {
    #[error("{path}: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    ScriptProp(#[from] ScriptPropError),
}

pub(crate) fn read_at<'de, T: Deserialize<'de>>(
    value: impl Deserializer<'de, Error = serde_json::Error>,
    prefix: &str,
) -> Result<T, NodeJsonError> {
    serde_path_to_error::deserialize(value).map_err(|error| NodeJsonError::Json {
        path: field_path(prefix, &error.path().to_string()),
        source: error.into_inner(),
    })
}

pub(crate) fn field_path(prefix: &str, field: &str) -> String {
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
