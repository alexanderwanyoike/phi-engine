use std::{collections::BTreeSet, fmt};

use phi_asset::AssetPath;

use serde::de::{value::MapAccessDeserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_path_to_error::{Path, Segment};

use crate::physics::{validate_entity_layers, validate_physics_entity};
use crate::scene_nodes::visit_scene_entities;
use crate::scene_upgrade::{PHYSICS_SCENE_VERSION, SCENE_VERSION};
use crate::script_props::{check_entity_props, ScriptPropError};
use crate::{CollisionLayerNames, EntityNode, SceneNode, ScenePhysicsError};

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
    fn into_scene_entity(self, path: &str) -> Result<EntityNode, ScriptPropError> {
        check_entity_props(&self.0, path)?;
        self.0.try_map_children(|index, child| {
            child
                .into_scene_entity(&format!("{path}.children[{index}]"))
                .map(SceneNode::from)
        })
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
        let root: PrefabEntity = serde_path_to_error::deserialize(&mut json).map_err(|error| {
            let path = error.path();
            if is_prefab_reference(path) {
                return D::Error::custom(format!(
                    "root.{path}: Prefabs inside prefabs are not in this version"
                ));
            }
            if path.iter().len() == 0 {
                return D::Error::custom(format!("root: {}", error.inner()));
            }
            D::Error::custom(format!("root.{error}"))
        })?;
        let prefab = Self {
            version,
            root: root.into_scene_entity("root").map_err(D::Error::custom)?,
        };
        prefab.validate_fields().map_err(D::Error::custom)?;
        Ok(prefab)
    }
}

fn is_prefab_reference(path: &Path) -> bool {
    let mut parts = path.iter();
    while let Some(Segment::Map { key }) = parts.next() {
        if key == "prefab" {
            return parts.next().is_none();
        }
        if key != "children" || !matches!(parts.next(), Some(Segment::Seq { .. })) {
            return false;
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
    /// Includes the paths of all child entities in the prefab.
    pub fn asset_paths(&self) -> BTreeSet<AssetPath> {
        self.nodes()
            .into_iter()
            .flat_map(|node| node.entity.asset_paths())
            .collect()
    }

    pub fn root(&self) -> &EntityNode {
        &self.root
    }

    /// Checks all physics fields and the layer names of a project.
    ///
    /// # Errors
    /// Gives the first invalid physics field, unsupported prefab version or unknown layer.
    pub fn validate_physics(&self, layers: &CollisionLayerNames) -> Result<(), ScenePhysicsError> {
        self.validate_fields()?;
        self.visit_entities(|entity, path| validate_entity_layers(entity, path, layers))
    }

    fn validate_fields(&self) -> Result<(), ScenePhysicsError> {
        self.visit_entities(|entity, path| {
            if self.version < PHYSICS_SCENE_VERSION {
                for (field, present) in [
                    ("body", entity.body.is_some()),
                    ("collider2d", entity.collider2d.is_some()),
                    ("collider3d", entity.collider3d.is_some()),
                    ("character_body", entity.character_body.is_some()),
                ] {
                    if present {
                        return Err(ScenePhysicsError::new(
                            path,
                            field,
                            format!("physics fields need prefab version {PHYSICS_SCENE_VERSION}"),
                        ));
                    }
                }
            }
            validate_physics_entity(entity, path)
        })
    }

    fn visit_entities(
        &self,
        mut check: impl FnMut(&EntityNode, &str) -> Result<(), ScenePhysicsError>,
    ) -> Result<(), ScenePhysicsError> {
        check(&self.root, "root")?;
        visit_scene_entities(&self.root.children, "root.children", check)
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
