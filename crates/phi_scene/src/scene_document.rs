mod export;
pub use export::export_scene;

use std::collections::{BTreeSet, HashSet};

use phi_asset::AssetPath;
use phi_core::{Entity, World};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::components::{Camera2DFile, Camera3DFile, DirectionalLightFile, PostProcessSettings};
use phi_json::error_at;

use crate::marker_check::check_animator;
use crate::model_placement::spawn_prepared_model;
use crate::physics::{
    set_joint_rests, validate_collision_layers, validate_physics_fields, visit_with_body_above,
};
use crate::prefab_placement::{prepare_prefab, spawn_prepared_prefab, PreparedPrefab};
use crate::prepared_attachments::PreparedAttachments;
use crate::prepared_images::PreparedImages;
use crate::prepared_meshes::PreparedMeshes;
use crate::prepared_models::PreparedModels;
use crate::rig_check::check_rig;
use crate::rig_placement::place_rig_parts;
use crate::scene_node::read_at;
use crate::scene_upgrade::{upgrade_scene, SCENE_VERSION};
use crate::{
    ancestors, despawn_tree, propagate_transforms, set_parent, BodyImpulses2D, BodyImpulses3D,
    BodyPoses2D, BodyPoses3D, ChildOf, CollisionLayerNames, EnvironmentFile, KeepTransform,
    MarkerFile, MarkerSource, PhysicsEvents, PrefabLibrary, PrefabPlacementError, SceneError,
    SceneNode, ScenePhysicsError, SceneRevision, SkyFile, SkyLightFile,
};

/// Sent after a scene replaces the entities and scene resources in the world.
#[derive(Debug, Clone, Copy)]
pub struct SceneLoaded;

#[derive(Debug, thiserror::Error)]
pub enum ScenePrepareError {
    #[error(transparent)]
    TextureLink(#[from] crate::TextureLinkError),
    #[error(transparent)]
    TextureCamera(#[from] crate::TextureCameraError),
    #[error(transparent)]
    ViewLayer(#[from] crate::ViewLayerError),
    #[error(transparent)]
    Physics(#[from] ScenePhysicsError),
    #[error(transparent)]
    Prefab(#[from] PrefabPlacementError),
    #[error(transparent)]
    Sprite(#[from] crate::SpriteAssetError),
    #[error(transparent)]
    Markers(Box<crate::MarkerFileError>),
    #[error("cannot prepare scene assets: {0}")]
    Assets(#[source] SceneError),
}

impl From<SceneError> for ScenePrepareError {
    fn from(error: SceneError) -> Self {
        match error {
            SceneError::SpriteAsset(source) => Self::Sprite(source),
            SceneError::TextureLink(source) => Self::TextureLink(source),
            SceneError::ViewLayer(source) => Self::ViewLayer(source),
            SceneError::Markers(source) => Self::Markers(source),
            SceneError::Physics(source) => Self::Physics(source),
            SceneError::PrefabPlacement(source) => Self::Prefab(source),
            source => Self::Assets(source),
        }
    }
}

/// A full scene document, as in a `.scn` file. Phi loads it at the start, and RPC can export it
/// while the game runs.
/// With `remote = "Self"`, serde makes the derived code as inherent functions, so that the
/// trait impls below can read each scene through the upgrade first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct SceneDocument {
    pub version: u32,
    #[serde(default)]
    pub camera2d: Camera2DFile,
    #[serde(default)]
    pub camera3d: Camera3DFile,
    #[serde(default)]
    pub directional_light: DirectionalLightFile,
    #[serde(skip_deserializing)]
    pub environment: EnvironmentFile,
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
    /// value in the scene in place of the line. A scene file is read with `parse_scene_json`,
    /// which first refuses a key two times in an object, as a `Value` keeps only the last one.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut scene = Value::deserialize(deserializer)?;
        upgrade_scene(&mut scene).map_err(D::Error::custom)?;
        let environment = EnvironmentFile::take_from(&mut scene).map_err(D::Error::custom)?;
        let nodes = scene
            .as_object_mut()
            .and_then(|object| object.remove("entities"));
        let mut track = serde_path_to_error::Track::new();
        let mut doc = Self::deserialize(serde_path_to_error::Deserializer::new(scene, &mut track))
            .map_err(|error| D::Error::custom(error_at(&track.path(), error)))?;
        doc.environment = environment;
        if let Some(nodes) = nodes {
            let nodes: Vec<Value> = read_at(nodes, "entities").map_err(D::Error::custom)?;
            doc.entities = nodes
                .into_iter()
                .enumerate()
                .map(|(index, node)| SceneNode::read_json(node, &format!("entities[{index}]")))
                .collect::<Result<_, _>>()
                .map_err(D::Error::custom)?;
        }
        validate_physics_fields(&doc.entities).map_err(D::Error::custom)?;
        Ok(doc)
    }
}

impl SceneDocument {
    /// The model placements of the scene tree, without those inside prefab instances.
    pub fn model_instances(&self) -> Vec<&crate::ModelInstanceNode> {
        SceneNode::model_instances(&self.entities)
    }

    /// Includes paths in the scene tree and in each prefab that the scene places. Gives an error
    /// if a prefab that the scene places uses a collision layer that is not in `layers`.
    pub fn asset_paths(
        &self,
        library: &PrefabLibrary,
        layers: &CollisionLayerNames,
    ) -> Result<BTreeSet<AssetPath>, PrefabPlacementError> {
        let mut paths = self.own_asset_paths();
        for (_, node) in self.nodes() {
            if let SceneNode::Prefab(instance) = node {
                paths.extend(prepare_prefab(library, instance, layers)?.asset_paths());
            }
        }
        Ok(paths)
    }

    fn own_asset_paths(&self) -> BTreeSet<AssetPath> {
        let mut paths = BTreeSet::new();
        paths.extend(
            self.environment
                .screen_effects
                .iter()
                .flatten()
                .map(|path| path.asset_path().clone()),
        );
        paths.extend(self.environment.sky.iter().flat_map(SkyFile::asset_paths));
        paths.extend(
            self.environment
                .sky_light_file
                .iter()
                .flat_map(SkyLightFile::asset_paths),
        );
        for (_, node) in self.nodes() {
            match node {
                SceneNode::Entity(entity) => paths.extend(entity.asset_paths()),
                SceneNode::Model(instance) => paths.extend(instance.asset_paths()),
                SceneNode::Prefab(_) => {}
            }
        }
        paths
    }

    /// The asset paths of the scene with the prefab library and the collision layers of `world`,
    /// as a load of the scene into `world` prepares its prefabs.
    pub fn world_asset_paths(
        &self,
        world: &World,
    ) -> Result<BTreeSet<AssetPath>, PrefabPlacementError> {
        self.asset_paths(
            world
                .get_resource::<PrefabLibrary>()
                .unwrap_or(&PrefabLibrary::default()),
            world
                .get_resource::<CollisionLayerNames>()
                .unwrap_or(&CollisionLayerNames::default()),
        )
    }

    /// Checks the physics fields and gives the first invalid field's JSON path.
    pub fn validate_physics(&self, layers: &CollisionLayerNames) -> Result<(), ScenePhysicsError> {
        validate_physics_fields(&self.entities)?;
        validate_collision_layers(&self.entities, layers)
    }

    /// Checks the camera targets and perspective settings.
    pub fn validate_texture_cameras(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), crate::TextureCameraError> {
        crate::scene_nodes::visit_scene_entities(&self.entities, "entities", |node, path| {
            crate::texture_camera::validate_node(node, path, textures)
        })
    }

    /// Checks the names of render textures used by materials and sprites.
    pub fn validate_texture_links(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), crate::TextureLinkError> {
        crate::scene_nodes::visit_scene_entities(&self.entities, "entities", |node, path| {
            crate::texture_link::validate_texture_node(node, path, textures)
        })
    }

    /// Checks the view layer names in this scene.
    pub fn validate_view_layers(
        &self,
        layers: &crate::ViewLayerNames,
    ) -> Result<(), crate::ViewLayerError> {
        layers
            .mask(&self.camera2d.layers)
            .map_err(|source| source.at("camera2d.layers".to_owned()))?;
        layers
            .mask(&self.camera3d.layers)
            .map_err(|source| source.at("camera3d.layers".to_owned()))?;
        layers
            .mask(&self.directional_light.shadow_caster_layers)
            .map_err(|source| source.at("directional_light.shadow_caster_layers".to_owned()))?;
        crate::scene_nodes::visit_scene_nodes(&self.entities, "entities", |node, path| {
            crate::view_layer::validate_node(node, path, layers)
        })
    }

    /// Checks every prefab placement, including collision layers, effective root properties and material render texture names.
    pub fn check_prefabs(
        &self,
        library: &PrefabLibrary,
        layers: &CollisionLayerNames,
        textures: &crate::RenderTextures,
    ) -> Result<(), PrefabPlacementError> {
        self.prepare_prefabs(library, layers, textures).map(drop)
    }

    fn prepare_prefabs(
        &self,
        library: &PrefabLibrary,
        layers: &CollisionLayerNames,
        textures: &crate::RenderTextures,
    ) -> Result<Vec<PreparedPrefab>, PrefabPlacementError> {
        let mut prefabs = Vec::new();
        visit_with_body_above(&self.entities, |node, path, above| {
            if let SceneNode::Prefab(instance) = node {
                let prefab = prepare_prefab(library, instance, layers)?;
                prefab.validate_texture_links(textures)?;
                prefab.check_joined_bodies(instance, path, above)?;
                prefabs.push(prefab);
            }
            Ok(())
        })?;
        Ok(prefabs)
    }

    fn nodes(&self) -> impl Iterator<Item = (String, &SceneNode)> {
        let mut pending: Vec<_> = self
            .entities
            .iter()
            .enumerate()
            .rev()
            .map(|(i, node)| (format!("entities[{i}]"), node))
            .collect();
        std::iter::from_fn(move || {
            let (path, node) = pending.pop()?;
            if let SceneNode::Entity(entity) = node {
                pending.extend(
                    entity
                        .children
                        .iter()
                        .enumerate()
                        .rev()
                        .map(|(i, node)| (format!("{path}.children[{i}]"), node)),
                );
            }
            Some((path, node))
        })
    }

    /// Checks this scene against the world's prefabs before it ends the current scene.
    pub fn prepare(&self, world: &mut World) -> Result<PreparedScene<'_>, ScenePrepareError> {
        let default_layers = CollisionLayerNames::default();
        let layers = world
            .get_resource::<CollisionLayerNames>()
            .unwrap_or(&default_layers);
        self.validate_physics(layers)?;
        let textures = world
            .get_resource::<crate::RenderTextures>()
            .cloned()
            .unwrap_or_default();
        self.validate_texture_cameras(&textures)?;
        self.validate_texture_links(&textures)?;
        let view_layers = crate::view_layer_names(world).clone();
        self.validate_view_layers(&view_layers)?;
        let empty = PrefabLibrary::default();
        let library = world.get_resource::<PrefabLibrary>().unwrap_or(&empty);
        let mut prefabs = self.prepare_prefabs(library, layers, &textures)?;
        for prefab in &prefabs {
            prefab.validate_texture_cameras(&textures)?;
            prefab.validate_view_layers(&view_layers)?;
        }
        let sprites = self
            .nodes()
            .filter_map(|(path, node)| match node {
                SceneNode::Entity(entity) => entity
                    .sprite2d
                    .as_ref()
                    .map(|sprite| (format!("{path}.sprite2d"), sprite)),
                SceneNode::Prefab(_) | SceneNode::Model(_) => None,
            })
            .chain(prefabs.iter().flat_map(PreparedPrefab::sprite_files));
        let mut paths = self.own_asset_paths();
        paths.extend(prefabs.iter().flat_map(PreparedPrefab::asset_paths));
        let images = PreparedImages::new(world, sprites, &paths)?;
        let meshes = PreparedMeshes::new(world, paths)?;
        meshes.check_materials(world, self.mesh_files(&prefabs))?;
        crate::ScreenEffects::resolve(world, &self.environment.screen_effects)?;
        let sky = crate::Sky::resolve(
            self.environment.sky.as_ref(),
            self.environment.sky_light_file.as_ref(),
            world,
        )?;
        let models = PreparedModels::new(
            world,
            SceneNode::model_instances(&self.entities)
                .into_iter()
                .chain(prefabs.iter().flat_map(PreparedPrefab::model_instances)),
        )?;
        crate::scene_nodes::visit_scene_nodes(
            &self.entities,
            "entities",
            |node, path| match node {
                SceneNode::Model(instance) => {
                    check_animator(world, instance, path)?;
                    check_rig(world, instance, models.get(&instance.model), path)
                        .map_err(SceneError::from)
                }
                SceneNode::Entity(_) | SceneNode::Prefab(_) => Ok(()),
            },
        )?;
        for prefab in &mut prefabs {
            prefab.check_animators(world)?;
            prefab.check_rigs(world, &models)?;
            prefab.prepare_attachments(&models)?;
        }
        let attachments =
            PreparedAttachments::for_scene(&self.entities, &models).map_err(SceneError::from)?;
        Ok(PreparedScene {
            doc: self,
            sky,
            textures,
            view_layers,
            prefabs,
            images,
            meshes,
            models,
            attachments,
        })
    }
}

impl SceneDocument {
    fn mesh_files<'a>(
        &'a self,
        prefabs: &'a [PreparedPrefab],
    ) -> impl Iterator<Item = (String, &'a crate::MeshFile)> {
        self.nodes()
            .filter_map(|(path, node)| Some((path, node.as_entity()?.mesh3d.as_ref()?)))
            .chain(prefabs.iter().flat_map(PreparedPrefab::mesh_files))
    }
}

/// A scene and the prefab library that passed its placement checks.
pub struct PreparedScene<'a> {
    doc: &'a SceneDocument,
    sky: crate::Sky,
    textures: crate::RenderTextures,
    view_layers: crate::ViewLayerNames,
    prefabs: Vec<PreparedPrefab>,
    images: PreparedImages,
    meshes: PreparedMeshes,
    models: PreparedModels,
    attachments: PreparedAttachments,
}

impl PreparedScene<'_> {
    /// Replaces the current scene. Gives the new entities depth-first, with world transforms.
    pub fn load(self, world: &mut World) -> Result<Vec<Entity>, SceneError> {
        if world
            .get_resource::<crate::RenderTextures>()
            .unwrap_or(&crate::RenderTextures::default())
            != &self.textures
        {
            return Err(crate::TextureCameraError::PreparedMismatch.into());
        }
        if crate::view_layer_names(world) != &self.view_layers {
            return Err(crate::ViewLayerError::PreparedMismatch.into());
        }
        self.images.check_target(world)?;
        self.meshes.check_target(world)?;
        self.meshes
            .check_materials(world, self.doc.mesh_files(&self.prefabs))?;
        self.models.check_target(world)?;
        self.sky.check(world)?;
        let effects = crate::ScreenEffects::resolve(world, &self.doc.environment.screen_effects)?;
        world.insert_resource(effects);
        world.insert_resource(self.sky);
        Ok(load_prepared_scene(
            world,
            self.doc,
            self.prefabs,
            &self.images,
            &self.meshes,
            &self.models,
            &self.attachments,
        ))
    }
}

/// Replaces the entities, cameras and scene settings. Invalid prefab placements leave the
/// world unchanged. Gives the new entities depth-first, with their world transforms ready.
pub fn load_scene_into_world(
    world: &mut World,
    doc: &SceneDocument,
) -> Result<Vec<Entity>, ScenePrepareError> {
    Ok(doc.prepare(world)?.load(world)?)
}

fn load_prepared_scene(
    world: &mut World,
    doc: &SceneDocument,
    prefabs: Vec<PreparedPrefab>,
    images: &PreparedImages,
    meshes: &PreparedMeshes,
    models: &PreparedModels,
    attachments: &PreparedAttachments,
) -> Vec<Entity> {
    let names = crate::view_layer_names(world);
    let camera2d = doc
        .camera2d
        .resolve(names)
        .expect("the prepared 2D camera layers are valid");
    let camera3d = doc
        .camera3d
        .resolve(names)
        .expect("the prepared 3D camera layers are valid");
    let sun = doc
        .directional_light
        .resolve(names)
        .expect("the prepared sun shadow caster layers are valid");
    for root in roots(world) {
        despawn_tree(world, root);
    }
    // A child that other code took out of `Children` is not in the tree of its root.
    for left in world.entities() {
        world.despawn(left);
    }

    world.remove_resource::<crate::SceneSourcePath>();
    world.remove_resource::<BodyImpulses2D>();
    world.remove_resource::<BodyImpulses3D>();
    world.remove_resource::<BodyPoses2D>();
    world.remove_resource::<BodyPoses3D>();
    world.remove_resource::<PhysicsEvents>();
    world.remove_resource::<crate::MarkerEvents>();
    world.insert_resource(camera2d);
    world.insert_resource(camera3d);
    world.insert_resource(sun);
    world.insert_resource(doc.environment.lighting);
    world.insert_resource(doc.post_process);

    let mut spawned = Vec::new();
    let mut starts = Vec::new();
    let mut prefabs = prefabs.into_iter();
    let mut pending: Vec<(&SceneNode, Option<Entity>, String)> = doc
        .entities
        .iter()
        .enumerate()
        .rev()
        .map(|(i, node)| (node, None, format!("entities[{i}]")))
        .collect();
    while let Some((node, parent, path)) = pending.pop() {
        starts.push(spawned.len());
        match node {
            SceneNode::Entity(node) => {
                let entity = world.spawn();
                node.insert_components(world, entity, images, meshes);
                if parent.is_some() {
                    set_parent(world, entity, parent, KeepTransform::Local)
                        .expect("a new entity under a parent that this load made cannot fail");
                }
                spawned.push(entity);
                pending.extend(
                    node.children
                        .iter()
                        .enumerate()
                        .rev()
                        .map(|(i, child)| (child, Some(entity), format!("{path}.children[{i}]"))),
                );
            }
            SceneNode::Model(instance) => {
                let source = MarkerSource {
                    file: MarkerFile::Scene,
                    node: path,
                };
                spawned.extend(spawn_prepared_model(
                    world,
                    models.get(&instance.model),
                    instance,
                    parent,
                    Some(source),
                ));
            }
            SceneNode::Prefab(instance) => {
                let prepared = prefabs
                    .next()
                    .expect("the scene prepared each prefab in order");
                spawned.extend(spawn_prepared_prefab(
                    world, prepared, instance, parent, images, meshes, models,
                ));
            }
        }
    }
    let spawned = attachments.attach(world, &starts, spawned, None);
    place_rig_parts(world, &spawned);
    set_joint_rests(world, &spawned);
    let root_order = spawned
        .iter()
        .copied()
        .filter(|&entity| world.get_component::<ChildOf>(entity).is_none())
        .collect();
    world.insert_resource(SceneRootOrder(root_order));
    propagate_transforms(world);
    world.resource_or_default::<SceneRevision>().record_load();
    world.send_event(SceneLoaded);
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

// Entity slots can be reused in a different order when a scene is loaded again.
struct SceneRootOrder(Vec<Entity>);

fn ordered_roots(world: &World) -> Vec<Entity> {
    let roots = roots(world);
    let Some(order) = world.get_resource::<SceneRootOrder>() else {
        return roots;
    };
    let mut remaining: HashSet<_> = roots.iter().copied().collect();
    let mut ordered: Vec<_> = order
        .0
        .iter()
        .copied()
        .filter(|entity| remaining.remove(entity))
        .collect();
    ordered.extend(
        roots
            .into_iter()
            .filter(|entity| remaining.contains(entity)),
    );
    ordered
}
