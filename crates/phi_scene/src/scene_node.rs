use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::{EntityNode, ModelInstance, ModelInstanceNode, PrefabInstanceNode, SceneError};
use phi_core::{Entity, World};

/// One entry in a scene tree. The prefab and model keys select instances.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum SceneNode {
    Entity(EntityNode),
    Prefab(PrefabInstanceNode),
    Model(ModelInstanceNode),
}

impl SceneNode {
    pub fn as_entity(&self) -> Option<&EntityNode> {
        match self {
            Self::Entity(entity) => Some(entity),
            Self::Prefab(_) | Self::Model(_) => None,
        }
    }

    pub fn as_model(&self) -> Option<&ModelInstanceNode> {
        match self {
            Self::Model(model) => Some(model),
            _ => None,
        }
    }

    pub(crate) fn model_instances(roots: &[Self]) -> Vec<&ModelInstanceNode> {
        let mut pending: Vec<_> = roots.iter().collect();
        let mut models = Vec::new();
        while let Some(node) = pending.pop() {
            match node {
                Self::Entity(entity) => pending.extend(&entity.children),
                Self::Model(model) => models.push(model),
                Self::Prefab(_) => {}
            }
        }
        models
    }

    pub(crate) fn from_tree(world: &World, root: Entity) -> Result<Self, SceneError> {
        if let Some(model) = world.get_component::<ModelInstance>(root) {
            Ok(Self::Model(model.to_node(world, root)))
        } else {
            EntityNode::from_tree(world, root).map(Self::Entity)
        }
    }

    pub(crate) fn read_json(value: Value, path: &str) -> Result<Self, NodeJsonError> {
        if value.get("prefab").is_some() {
            return read_at(value, path).map(Self::Prefab);
        }
        if value.get("model").is_some() {
            return read_at(value, path).map(Self::Model);
        }
        let entity: EntityNode<Value> = read_at(value, path)?;
        entity
            .try_map_children(|index, child| {
                Self::read_json(child, &field_path(path, &format!("children[{index}]")))
            })
            .map(Self::Entity)
    }
}

impl<'de> Deserialize<'de> for SceneNode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::read_json(Value::deserialize(deserializer)?, "").map_err(D::Error::custom)
    }
}

impl From<EntityNode> for SceneNode {
    fn from(entity: EntityNode) -> Self {
        Self::Entity(entity)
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
