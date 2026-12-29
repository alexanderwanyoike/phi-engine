use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::physics::BodiesAbove;
use crate::script_props::{check_entity_props, check_prefab_instance_props, ScriptPropError};
use crate::{EntityNode, ModelInstance, ModelInstanceNode, PrefabInstanceNode, SceneError};
use phi_core::{Entity, World};
use phi_json::path_text;

/// One entry in a scene tree. The prefab and model keys select instances.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum SceneNode {
    Entity(Box<EntityNode>),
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

    pub(crate) fn from_tree(
        world: &World,
        root: Entity,
        above: &BodiesAbove,
    ) -> Result<Self, SceneError> {
        if let Some(model) = world.get_component::<ModelInstance>(root) {
            Ok(Self::Model(model.to_node(world, root)?))
        } else {
            EntityNode::from_tree(world, root, above).map(Self::from)
        }
    }

    pub(crate) fn read_json(value: Value, path: &str) -> Result<Self, NodeJsonError> {
        if value.get("prefab").is_some() {
            let instance = read_at(value, path)?;
            check_prefab_instance_props(&instance, path)?;
            return Ok(Self::Prefab(instance));
        }
        if value.get("model").is_some() {
            return read_at(value, path).map(Self::Model);
        }
        check_particles(&value, path)?;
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
    #[error("{0}")]
    Effect(String),
}

pub(crate) fn read_at<'de, T: Deserialize<'de>>(
    value: impl Deserializer<'de, Error = serde_json::Error>,
    prefix: &str,
) -> Result<T, NodeJsonError> {
    serde_path_to_error::deserialize(value).map_err(|error| NodeJsonError::Json {
        path: field_path(prefix, &path_text(error.path())),
        source: error.into_inner(),
    })
}

/// The scene reader adds its path before the message of a value, so the particles field reads
/// first with the effect file reader, which gives the whole path in one message.
pub(crate) fn check_particles(entity: &Value, path: &str) -> Result<(), NodeJsonError> {
    let Some(particles) = entity.get("particles") else {
        return Ok(());
    };
    crate::ParticlesFile::check_json(particles).map_err(|error| {
        NodeJsonError::Effect(error.within(&field_path(path, "particles")).to_string())
    })
}

pub(crate) fn field_path(prefix: &str, field: &str) -> String {
    if prefix.is_empty() {
        field.to_owned()
    } else if field.is_empty() {
        prefix.to_owned()
    } else if field.starts_with('[') {
        format!("{prefix}{field}")
    } else {
        format!("{prefix}.{field}")
    }
}
