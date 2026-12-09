use std::collections::BTreeSet;

use phi_asset::AssetPath;
use phi_core::{Entity, World};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::components::{Camera2D, Camera3D, DirectionalLight, PostProcessSettings};
use crate::model_placement::spawn_prepared_model;
use crate::prefab_placement::{prepare_prefab, spawn_prepared_prefab, PreparedPrefab};
use crate::prepared_meshes::PreparedMeshes;
use crate::prepared_models::PreparedModels;
use crate::scene_node::read_at;
use crate::scene_upgrade::{upgrade_scene, SCENE_VERSION};
use crate::{
    ancestors, despawn_tree, propagate_transforms, set_parent, Environment, KeepTransform,
    PrefabLibrary, PrefabPlacementError, SceneError, SceneNode,
};

/// A full scene document, as in a `.scn` file. Phi loads it at the start, and RPC can export it
/// while the game runs.
/// With `remote = "Self"`, serde makes the derived code as inherent functions, so that the
/// trait impls below can read each scene through the upgrade first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct SceneDocument {
    pub version: u32,
    #[serde(default)]
    pub camera2d: Camera2D,
    #[serde(default)]
    pub camera3d: Camera3D,
    #[serde(default)]
    pub directional_light: DirectionalLight,
    #[serde(default)]
    pub environment: Environment,
    #[serde(default)]
    pub post_process: PostProcessSettings,
    /// The roots, each with its children nested.
    #[serde(default)]
    pub entities: Vec<SceneNode>,
}

impl Serialize for SceneDocument {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for SceneDocument {
    /// Each way in (a scene file, the web start and RPC) goes through here, so each one gets
    /// the upgrade of an older scene. A `Value` has no lines, so an error gives the path of the
    /// value in the scene in place of the line.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut scene = Value::deserialize(deserializer)?;
        upgrade_scene(&mut scene).map_err(D::Error::custom)?;
        let nodes = scene
            .as_object_mut()
            .and_then(|object| object.remove("entities"));
        let mut track = serde_path_to_error::Track::new();
        let mut doc = Self::deserialize(serde_path_to_error::Deserializer::new(scene, &mut track))
            .map_err(|error| {
                D::Error::custom(serde_path_to_error::Error::new(track.path(), error))
            })?;
        if let Some(nodes) = nodes {
            let nodes: Vec<Value> = read_at(nodes, "entities").map_err(D::Error::custom)?;
            doc.entities = nodes
                .into_iter()
                .enumerate()
                .map(|(index, node)| SceneNode::read_json(node, &format!("entities[{index}]")))
                .collect::<Result<_, _>>()
                .map_err(D::Error::custom)?;
        }
        Ok(doc)
    }
}

/// Writes the live scene, including mesh asset paths.
/// # Errors
/// Returns an error if a mesh handle does not name a primitive.
pub fn export_scene(world: &World) -> Result<SceneDocument, SceneError> {
    Ok(SceneDocument {
        version: SCENE_VERSION,
        camera2d: world
            .get_resource::<Camera2D>()
            .copied()
            .unwrap_or_default(),
        camera3d: world
            .get_resource::<Camera3D>()
            .copied()
            .unwrap_or_default(),
        directional_light: world
            .get_resource::<DirectionalLight>()
            .copied()
            .unwrap_or_default(),
        environment: world
            .get_resource::<Environment>()
            .copied()
            .unwrap_or_default(),
        post_process: world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default(),
        entities: roots(world)
            .into_iter()
            .map(|root| SceneNode::from_tree(world, root))
            .collect::<Result<_, _>>()?,
    })
}

impl SceneDocument {
    /// Includes paths in the scene tree and in each prefab that the scene places.
    pub fn asset_paths(
        &self,
        library: &PrefabLibrary,
    ) -> Result<BTreeSet<AssetPath>, PrefabPlacementError> {
        let mut paths = BTreeSet::new();
        let mut nodes: Vec<_> = self.entities.iter().collect();
        while let Some(node) = nodes.pop() {
            match node {
                SceneNode::Entity(entity) => {
                    paths.extend(entity.asset_paths());
                    nodes.extend(&entity.children);
                }
                SceneNode::Model(instance) => {
                    paths.insert(instance.model.asset_path().clone());
                }
                SceneNode::Prefab(instance) => {
                    let prepared = prepare_prefab(library, instance)?;
                    paths.extend(prepared.asset_paths());
                }
            }
        }
        Ok(paths)
    }

    /// Checks every prefab placement before the scene can replace the current scene.
    pub fn check_prefabs(&self, library: &PrefabLibrary) -> Result<(), PrefabPlacementError> {
        self.prepare_prefabs(library).map(drop)
    }

    fn prepare_prefabs(
        &self,
        library: &PrefabLibrary,
    ) -> Result<Vec<PreparedPrefab>, PrefabPlacementError> {
        let mut prefabs = Vec::new();
        let mut nodes: Vec<_> = self.entities.iter().rev().collect();
        while let Some(node) = nodes.pop() {
            match node {
                SceneNode::Entity(entity) => nodes.extend(entity.children.iter().rev()),
                SceneNode::Model(_) => {}
                SceneNode::Prefab(instance) => {
                    prefabs.push(prepare_prefab(library, instance)?);
                }
            }
        }
        Ok(prefabs)
    }

    /// Checks this scene against the world's prefabs before it ends the current scene.
    pub fn prepare(&self, world: &mut World) -> Result<PreparedScene<'_>, SceneError> {
        let empty = PrefabLibrary::default();
        let library = world.get_resource::<PrefabLibrary>().unwrap_or(&empty);
        let prefabs = self.prepare_prefabs(library)?;
        let paths = self.asset_paths(library)?;
        let meshes = PreparedMeshes::new(world, paths)?;
        let models = PreparedModels::new(
            world,
            SceneNode::model_instances(&self.entities)
                .into_iter()
                .chain(prefabs.iter().flat_map(PreparedPrefab::model_instances)),
        )?;
        Ok(PreparedScene {
            doc: self,
            prefabs,
            meshes,
            models,
        })
    }
}

/// A scene and the prefab library that passed its placement checks.
pub struct PreparedScene<'a> {
    doc: &'a SceneDocument,
    prefabs: Vec<PreparedPrefab>,
    meshes: PreparedMeshes,
    models: PreparedModels,
}

impl PreparedScene<'_> {
    /// Replaces the current scene. Gives the new entities depth-first, with world transforms.
    pub fn load(self, world: &mut World) -> Result<Vec<Entity>, SceneError> {
        self.meshes.check_target(world)?;
        self.models.check_target(world)?;
        Ok(load_prepared_scene(
            world,
            self.doc,
            self.prefabs,
            &self.meshes,
            &self.models,
        ))
    }
}

/// Replaces the entities, cameras and scene settings. Invalid prefab placements leave the
/// world unchanged. Gives the new entities depth-first, with their world transforms ready.
pub fn load_scene_into_world(
    world: &mut World,
    doc: &SceneDocument,
) -> Result<Vec<Entity>, SceneError> {
    doc.prepare(world)?.load(world)
}

fn load_prepared_scene(
    world: &mut World,
    doc: &SceneDocument,
    prefabs: Vec<PreparedPrefab>,
    meshes: &PreparedMeshes,
    models: &PreparedModels,
) -> Vec<Entity> {
    for root in roots(world) {
        despawn_tree(world, root);
    }
    // A child that other code took out of `Children` is not in the tree of its root.
    for left in world.entities() {
        world.despawn(left);
    }

    world.insert_resource(doc.camera2d);
    world.insert_resource(doc.camera3d);
    world.insert_resource(doc.directional_light);
    world.insert_resource(doc.environment);
    world.insert_resource(doc.post_process);

    let mut spawned = Vec::new();
    let mut prefabs = prefabs.into_iter();
    let mut pending: Vec<(&SceneNode, Option<Entity>)> =
        doc.entities.iter().rev().map(|node| (node, None)).collect();
    while let Some((node, parent)) = pending.pop() {
        match node {
            SceneNode::Entity(node) => {
                let entity = world.spawn();
                node.insert_components(world, entity, meshes);
                if parent.is_some() {
                    set_parent(world, entity, parent, KeepTransform::Local)
                        .expect("a new entity under a parent that this load made cannot fail");
                }
                spawned.push(entity);
                pending.extend(
                    node.children
                        .iter()
                        .rev()
                        .map(|child| (child, Some(entity))),
                );
            }
            SceneNode::Model(instance) => {
                spawned.extend(spawn_prepared_model(
                    world,
                    models.get(&instance.model),
                    instance,
                    parent,
                ));
            }
            SceneNode::Prefab(instance) => {
                let prepared = prefabs
                    .next()
                    .expect("the scene prepared each prefab in order");
                spawned.extend(spawn_prepared_prefab(
                    world, prepared, instance, parent, meshes, models,
                ));
            }
        }
    }
    propagate_transforms(world);
    spawned
}

/// The entities without a live parent, in world order.
fn roots(world: &World) -> Vec<Entity> {
    world
        .entities()
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none())
        .collect()
}
