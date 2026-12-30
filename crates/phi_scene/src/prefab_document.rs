use std::{collections::BTreeSet, fmt};

use phi_asset::AssetPath;

use serde::de::{value::MapAccessDeserializer, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{
    value::{to_raw_value, RawValue},
    Value,
};

use crate::physics::{
    check_prefab_bodies, validate_entity_layers, validate_joint_fields, validate_physics_entity,
    BodiesAbove, DimensionParts, NodeParts,
};
use crate::scene_node::{check_particles, read_at};
use crate::scene_nodes::visit_scene_entities;
use crate::scene_upgrade::{
    check_prefab_fields, node_version_21_to_22, node_version_23_to_24, PHYSICS_SCENE_VERSION,
    SCENE_VERSION,
};
use crate::script_props::check_entity_props;
use crate::{CollisionLayerNames, EntityNode, ModelInstanceNode, SceneNode, ScenePhysicsError};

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

/// A prefab file is read with `parse_prefab_json`, which first refuses a key two times in an
/// object. This parse reads the root as a `Value`, which keeps only the last of two equal keys.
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
        // The first parse checks the nesting limit and selects node types.
        let mut value: Value = serde_json::from_str(root.get()).map_err(D::Error::custom)?;
        check_prefab_fields(&value, u64::from(version)).map_err(D::Error::custom)?;
        // The raw root stays when nothing changes, so a typed error gives its line and column.
        let root = if upgrade_prefab_root(version, &mut value) {
            to_raw_value(&value).map_err(D::Error::custom)?
        } else {
            root
        };
        let root = read_node(&root, &value, "root").map_err(D::Error::custom)?;
        let prefab = Self { version, root };
        prefab.validate_fields().map_err(D::Error::custom)?;
        Ok(prefab)
    }
}

/// Brings the root of a prefab file of `version` to the current version. Gives `true` if it
/// changed the root.
pub(crate) fn upgrade_prefab_root(version: u32, root: &mut Value) -> bool {
    let cameras = version < 22 && node_version_21_to_22(root);
    let shapes = version < 24 && node_version_23_to_24(root);
    cameras || shapes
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
    check_particles(value, path).map_err(|error| error.to_string())?;
    let entity: EntityNode<Box<RawValue>> =
        read_at(&mut json, path).map_err(|error| error.to_string())?;
    check_entity_props(&entity, path).map_err(|error| error.to_string())?;
    let children = value
        .get("children")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    entity
        .try_map_children(|index, child| {
            let path = format!("{path}.children[{index}]");
            read_node(&child, &children[index], &path)
        })
        .map(SceneNode::from)
}

/// A node in depth-first order and the index of its parent in the same list.
#[derive(Debug, Clone)]
pub struct PrefabNode<'a> {
    pub parent_index: Option<usize>,
    pub node: &'a SceneNode,
    /// The JSON path of the node in the prefab file.
    pub path: String,
}

impl PrefabDocument {
    pub fn asset_paths(&self) -> BTreeSet<AssetPath> {
        let mut paths = BTreeSet::new();
        for node in self.nodes() {
            match node.node {
                SceneNode::Entity(entity) => paths.extend(entity.asset_paths()),
                SceneNode::Model(model) => paths.extend(model.asset_paths()),
                SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
            }
        }
        paths
    }

    pub fn root(&self) -> &SceneNode {
        &self.root
    }

    /// Takes the `physics_rig` of each model node of `saved` at the same JSON path and with the
    /// same model. Gives `true` if a rig changed.
    pub(crate) fn take_rigs_from(&mut self, saved: &PrefabDocument) -> bool {
        let rigs: Vec<(String, &ModelInstanceNode)> = saved
            .nodes()
            .into_iter()
            .filter_map(|node| match node.node {
                SceneNode::Model(instance) => Some((node.path, instance)),
                SceneNode::Entity(_) | SceneNode::Prefab(_) => None,
            })
            .collect();
        let mut changed = false;
        let mut pending = vec![(&mut self.root, "root".to_owned())];
        while let Some((node, path)) = pending.pop() {
            match node {
                SceneNode::Entity(entity) => pending.extend(
                    entity
                        .children
                        .iter_mut()
                        .enumerate()
                        .map(|(i, child)| (child, format!("{path}.children[{i}]"))),
                ),
                SceneNode::Model(instance) => {
                    let new = rigs
                        .iter()
                        .find(|(found, saved)| *found == path && saved.model == instance.model)
                        .and_then(|(_, saved)| saved.physics_rig.as_ref());
                    if let Some(new) = new.filter(|new| instance.physics_rig.as_ref() != Some(new))
                    {
                        instance.physics_rig = Some(new.clone());
                        changed = true;
                    }
                }
                SceneNode::Prefab(_) => {}
            }
        }
        changed
    }

    /// The model placements of the prefab tree.
    pub fn model_instances(&self) -> Vec<&ModelInstanceNode> {
        SceneNode::model_instances(std::slice::from_ref(&self.root))
    }

    /// Checks all physics fields and the layer names of a project.
    ///
    /// # Errors
    /// Gives the first invalid physics field, unsupported prefab version or unknown layer.
    pub fn validate_physics(&self, layers: &CollisionLayerNames) -> Result<(), ScenePhysicsError> {
        self.validate_fields()?;
        self.visit_entities(|entity, path| validate_entity_layers(entity, path, layers))
    }

    /// Checks the camera targets and perspective settings.
    pub fn validate_texture_cameras(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), crate::TextureCameraError> {
        self.visit_entities(|node, path| crate::texture_camera::validate_node(node, path, textures))
    }

    /// Checks the names of render textures used by materials and sprites.
    pub fn validate_texture_links(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), crate::TextureLinkError> {
        self.visit_entities(|node, path| {
            crate::texture_link::validate_texture_node(node, path, textures)
        })
    }

    /// Checks the view layer names in this prefab.
    pub fn validate_view_layers(
        &self,
        layers: &crate::ViewLayerNames,
    ) -> Result<(), crate::ViewLayerError> {
        crate::view_layer::validate_node(&self.root, "root", layers)?;
        if let Some(root) = self.root.as_entity() {
            crate::scene_nodes::visit_scene_nodes(
                &root.children,
                "root.children",
                |node, path| crate::view_layer::validate_node(node, path, layers),
            )?;
        }
        Ok(())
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
            validate_physics_entity(entity, path)?;
            let parts = NodeParts::new(entity);
            if path == "root" && parts.has_body() && parts.dimension().is_none() {
                // A placement can give the transform, so it checks the joint.
                return Ok(());
            }
            validate_joint_fields(&parts, path)
        })?;
        // A joint can join a body above the placement, so only a placement can check its body above.
        check_prefab_bodies(
            self,
            None,
            &BodiesAbove::default(),
            BodiesAbove::check_collider,
        )
    }

    fn visit_entities<E>(
        &self,
        mut check: impl FnMut(&EntityNode, &str) -> Result<(), E>,
    ) -> Result<(), E> {
        if let Some(root) = self.root.as_entity() {
            check(root, "root")?;
            visit_scene_entities(&root.children, "root.children", check)?;
        }
        Ok(())
    }

    /// Lists the nodes in depth-first order, with each parent before its children.
    #[must_use]
    pub fn nodes(&self) -> Vec<PrefabNode<'_>> {
        let mut nodes = Vec::new();
        let mut pending = vec![(&self.root, None, "root".to_owned())];
        while let Some((node, parent_index, path)) = pending.pop() {
            let index = nodes.len();
            if let SceneNode::Entity(entity) = node {
                pending.extend(
                    entity
                        .children
                        .iter()
                        .enumerate()
                        .rev()
                        .map(|(i, child)| (child, Some(index), format!("{path}.children[{i}]"))),
                );
            }
            nodes.push(PrefabNode {
                parent_index,
                node,
                path,
            });
        }
        nodes
    }
}
