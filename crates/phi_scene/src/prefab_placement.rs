use crate::marker_check::check_animator;
use crate::model_placement::spawn_prepared_model;
use crate::prepared_attachments::PreparedAttachments;
use crate::prepared_meshes::PreparedMeshes;
use crate::prepared_models::PreparedModels;
use crate::rig_check::check_rig;
use crate::rig_placement::place_rig_parts;
use std::sync::Arc;

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use thiserror::Error;

use crate::physics::{
    check_prefab_bodies, live_bodies_above_children, set_joint_rests, validate_entity_layers,
    validate_joint_fields, validate_physics_dimensions, validate_physics_entity, BodiesAbove,
    NodeParts,
};
use crate::prefab_component_override::{PrefabComponentOverride, RootPropertyError};
use crate::prepared_images::PreparedImages;
use crate::{
    set_parent, CollisionLayerNames, EntityNode, HierarchyError, KeepTransform, MarkerFile,
    MarkerSource, ModelInstanceNode, PrefabDocument, PrefabInstance, PrefabInstanceNode,
    PrefabLibrary, PrefabLibraryError, ProjectPath, SceneError, SceneNode, ScenePhysicsError,
    ScriptComponents, SpriteFile,
};

#[derive(Debug, Error)]
pub enum PrefabPlacementError {
    #[error("prefab {path}: {source}")]
    TextureLink {
        path: String,
        #[source]
        source: crate::TextureLinkError,
    },
    #[error("prefab {path}: {source}")]
    TextureCamera {
        path: String,
        #[source]
        source: crate::TextureCameraError,
    },
    #[error("prefab {path}: {source}")]
    ViewLayer {
        path: String,
        #[source]
        source: crate::ViewLayerError,
    },
    #[error("cannot place prefab {path}: {source}")]
    Lookup {
        path: String,
        #[source]
        source: PrefabLibraryError,
    },
    #[error("prefab {path} has no component {component} on its root")]
    UnknownRootComponent { path: String, component: String },
    #[error(
        "prefab {path} has both an engine and a script component named {component} on its root"
    )]
    AmbiguousRootComponent { path: String, component: String },
    #[error("prefab {path} has invalid props.{component}{source}")]
    InvalidRootProperty {
        path: String,
        component: String,
        #[source]
        source: RootPropertyError,
    },
    #[error("the root rotation of prefab placement {0} must be finite and not zero")]
    InvalidRootRotation(String),
    #[error("prefab {path}: {source}")]
    Markers {
        path: String,
        #[source]
        source: Box<crate::MarkerFileError>,
    },
    #[error("prefab {path}: {source}")]
    Rig {
        path: String,
        #[source]
        source: Box<ScenePhysicsError>,
    },
    #[error("prefab {path} has invalid physics: {source}")]
    Physics {
        path: String,
        #[source]
        source: Box<ScenePhysicsError>,
    },
}

pub(crate) struct PreparedPrefab {
    path: ProjectPath,
    prefab: Arc<PrefabDocument>,
    root: Option<Box<EntityNode>>,
    attachments: PreparedAttachments,
}

impl PreparedPrefab {
    pub(crate) fn validate_texture_cameras(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), PrefabPlacementError> {
        self.prefab
            .validate_texture_cameras(textures)
            .map_err(|source| PrefabPlacementError::TextureCamera {
                path: self.path.as_str().to_owned(),
                source,
            })
    }

    pub(crate) fn validate_texture_links(
        &self,
        textures: &crate::RenderTextures,
    ) -> Result<(), PrefabPlacementError> {
        let at = |source| PrefabPlacementError::TextureLink {
            path: self.path.as_str().to_owned(),
            source,
        };
        self.prefab.validate_texture_links(textures).map_err(at)?;
        if let Some(root) = &self.root {
            crate::texture_link::validate_texture_node(root, "root", textures).map_err(at)?;
        }
        Ok(())
    }

    pub(crate) fn validate_view_layers(
        &self,
        layers: &crate::ViewLayerNames,
    ) -> Result<(), PrefabPlacementError> {
        let at = |source| PrefabPlacementError::ViewLayer {
            path: self.path.as_str().to_owned(),
            source,
        };
        self.prefab.validate_view_layers(layers).map_err(at)?;
        if let Some(root) = &self.root {
            crate::view_layer::validate_entity(root, "root", layers).map_err(at)?;
        }
        Ok(())
    }

    /// Checks the prefab as this placement gives it, below the bodies `above` of the scene.
    pub(crate) fn check_joined_bodies(
        &self,
        instance: &PrefabInstanceNode,
        path: &str,
        above: &BodiesAbove,
    ) -> Result<(), PrefabPlacementError> {
        self.check_bodies(instance, path, above, BodiesAbove::check)
    }

    fn has_joint(&self) -> bool {
        self.prefab.nodes().iter().any(|node| {
            node.node
                .as_entity()
                .is_some_and(|entity| entity.joint.is_some())
        })
    }

    fn check_bodies(
        &self,
        instance: &PrefabInstanceNode,
        path: &str,
        above: &BodiesAbove,
        check: impl Fn(&BodiesAbove, &NodeParts<'_>, &str) -> Result<(), ScenePhysicsError>,
    ) -> Result<(), PrefabPlacementError> {
        check_prefab_bodies(&self.prefab, Some((instance, path)), above, check).map_err(|source| {
            PrefabPlacementError::Physics {
                path: self.path.as_str().to_owned(),
                source: Box::new(source),
            }
        })
    }

    pub(crate) fn prepare_attachments(
        &mut self,
        models: &PreparedModels,
    ) -> Result<(), SceneError> {
        self.attachments = PreparedAttachments::for_prefab(self.prefab.root(), models)?;
        Ok(())
    }

    /// Checks the `animator` field of each model placement against the ready clips.
    pub(crate) fn check_animators(&self, world: &mut World) -> Result<(), SceneError> {
        for node in self.prefab.nodes() {
            if let SceneNode::Model(instance) = node.node {
                check_animator(world, instance, &node.path).map_err(|error| match error {
                    SceneError::Markers(source) => PrefabPlacementError::Markers {
                        path: self.path.as_str().to_owned(),
                        source,
                    }
                    .into(),
                    error => error,
                })?;
            }
        }
        Ok(())
    }

    /// Checks the `physics_rig` field of each model placement with its loaded model.
    pub(crate) fn check_rigs(
        &self,
        world: &World,
        models: &PreparedModels,
    ) -> Result<(), PrefabPlacementError> {
        for node in self.prefab.nodes() {
            if let SceneNode::Model(instance) = node.node {
                check_rig(world, instance, models.get(&instance.model), &node.path).map_err(
                    |source| PrefabPlacementError::Rig {
                        path: self.path.as_str().to_owned(),
                        source: Box::new(source),
                    },
                )?;
            }
        }
        Ok(())
    }

    pub(crate) fn model_instances(&self) -> Vec<&ModelInstanceNode> {
        self.prefab.model_instances()
    }

    pub(crate) fn mesh_files(&self) -> impl Iterator<Item = (String, &crate::MeshFile)> {
        self.prefab
            .nodes()
            .into_iter()
            .enumerate()
            .filter_map(|(index, node)| {
                let entity = if index == 0 {
                    self.root.as_deref().or_else(|| node.node.as_entity())
                } else {
                    node.node.as_entity()
                };
                let mesh = entity?.mesh3d.as_ref()?;
                Some((format!("prefab {} node[{index}]", self.path.as_str()), mesh))
            })
    }

    pub(crate) fn sprite_files(&self) -> impl Iterator<Item = (String, &SpriteFile)> {
        self.prefab
            .nodes()
            .into_iter()
            .enumerate()
            .filter_map(|(index, node)| {
                node.node
                    .as_entity()
                    .and_then(|entity| entity.sprite2d.as_ref())
                    .map(|sprite| {
                        (
                            format!("prefab {} node[{index}].sprite2d", self.path.as_str()),
                            sprite,
                        )
                    })
            })
            .chain(
                self.root
                    .as_deref()
                    .and_then(|root| root.sprite2d.as_ref())
                    .map(|sprite| {
                        (
                            format!("prefab {} props.Sprite2D", self.path.as_str()),
                            sprite,
                        )
                    }),
            )
    }

    pub(crate) fn asset_paths(&self) -> std::collections::BTreeSet<phi_asset::AssetPath> {
        let mut paths = self.prefab.asset_paths();
        if let Some(root) = self.root.as_deref() {
            paths.extend(root.asset_paths());
        }
        paths
    }
}

/// Places a prefab under an optional parent. Gives its root. An invalid instance leaves the
/// world unchanged.
pub fn spawn_prefab(
    world: &mut World,
    library: &PrefabLibrary,
    instance: &PrefabInstanceNode,
    parent: Option<Entity>,
) -> Result<Entity, SceneError> {
    if let Some(parent) = parent.filter(|&parent| !world.is_alive(parent)) {
        return Err(HierarchyError::ParentNotFound(parent.to_u64()).into());
    }
    let default_layers = CollisionLayerNames::default();
    let layers = world
        .get_resource::<CollisionLayerNames>()
        .unwrap_or(&default_layers);
    let mut prepared = prepare_prefab(library, instance, layers)?;
    if prepared.has_joint() {
        // A collider that cannot join its body is only a warning of the physics in a running game.
        let above = live_bodies_above_children(world, parent);
        prepared.check_bodies(instance, "the spawn", &above, BodiesAbove::check_joint)?;
    }
    prepared.validate_texture_cameras(
        world
            .get_resource::<crate::RenderTextures>()
            .unwrap_or(&crate::RenderTextures::default()),
    )?;
    prepared.validate_texture_links(
        world
            .get_resource::<crate::RenderTextures>()
            .unwrap_or(&crate::RenderTextures::default()),
    )?;
    prepared.validate_view_layers(crate::view_layer_names(world))?;
    let paths = prepared.asset_paths();
    let images = PreparedImages::new(world, prepared.sprite_files(), &paths)?;
    let meshes = PreparedMeshes::new(world, paths)?;
    meshes.check_materials(world, prepared.mesh_files())?;
    let models = PreparedModels::new(world, prepared.model_instances())?;
    prepared.check_animators(world)?;
    prepared.check_rigs(world, &models)?;
    prepared.prepare_attachments(&models)?;
    let spawned =
        spawn_prepared_prefab(world, prepared, instance, parent, &images, &meshes, &models);
    place_rig_parts(world, &spawned);
    set_joint_rests(world, &spawned);
    Ok(spawned[0])
}

pub(crate) fn prepare_prefab(
    library: &PrefabLibrary,
    instance: &PrefabInstanceNode,
    layers: &CollisionLayerNames,
) -> Result<PreparedPrefab, PrefabPlacementError> {
    let (path, prefab) =
        library
            .resolve(&instance.prefab)
            .map_err(|source| PrefabPlacementError::Lookup {
                path: instance.prefab.clone(),
                source,
            })?;
    if instance
        .transform3d
        .is_some_and(|patch| !patch.has_valid_rotation())
    {
        return Err(PrefabPlacementError::InvalidRootRotation(
            path.as_str().to_owned(),
        ));
    }
    let root = prefab.root().as_entity();
    let physics_error = |source| PrefabPlacementError::Physics {
        path: path.as_str().to_owned(),
        source: Box::new(source),
    };
    prefab.validate_physics(layers).map_err(physics_error)?;
    let mut components = Vec::new();
    for (component, props) in &instance.props {
        let engine = root
            .map_or(Ok(None), |root| {
                PrefabComponentOverride::read(root, component, props)
            })
            .map_err(|source| PrefabPlacementError::InvalidRootProperty {
                path: path.as_str().to_owned(),
                component: component.clone(),
                source,
            })?;
        let script = root.is_some_and(|root| {
            root.scripts
                .iter()
                .any(|script| script.component == *component)
        });
        match (engine, script) {
            (Some(engine), false) => components.push(engine),
            (None, true) => {}
            (Some(_), true) => {
                return Err(PrefabPlacementError::AmbiguousRootComponent {
                    path: path.as_str().to_owned(),
                    component: component.clone(),
                });
            }
            (None, false) => {
                return Err(PrefabPlacementError::UnknownRootComponent {
                    path: path.as_str().to_owned(),
                    component: component.clone(),
                });
            }
        }
    }
    let overridden_root = if components.is_empty() {
        None
    } else {
        let mut effective = root.expect("root props require an entity").clone();
        effective.children.clear();
        for component in components {
            component.apply(&mut effective);
        }
        validate_physics_entity(&effective, "root").map_err(physics_error)?;
        validate_entity_layers(&effective, "root", layers).map_err(physics_error)?;
        Some(Box::new(effective))
    };
    if let Some(effective) = overridden_root.as_deref().or(root) {
        let parts = NodeParts::placed(effective, instance);
        validate_physics_dimensions(&parts, "root").map_err(physics_error)?;
        validate_joint_fields(&parts, "root").map_err(physics_error)?;
    }
    Ok(PreparedPrefab {
        path,
        prefab: Arc::clone(prefab),
        root: overridden_root,
        attachments: PreparedAttachments::default(),
    })
}

pub(crate) fn spawn_prepared_prefab(
    world: &mut World,
    prepared: PreparedPrefab,
    instance: &PrefabInstanceNode,
    parent: Option<Entity>,
    images: &PreparedImages,
    meshes: &PreparedMeshes,
    models: &PreparedModels,
) -> Vec<Entity> {
    let nodes = prepared.prefab.nodes();
    let mut spawned = Vec::new();
    let mut node_entities = Vec::with_capacity(nodes.len());
    let mut starts = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.into_iter().enumerate() {
        starts.push(spawned.len());
        let parent = node
            .parent_index
            .map(|index| node_entities[index])
            .or(parent);
        match node.node {
            SceneNode::Entity(node) => {
                let entity = world.spawn();
                let source = if index == 0 {
                    prepared.root.as_deref().unwrap_or(node)
                } else {
                    node
                };
                source.insert_components(world, entity, images, meshes);
                if let Some(parent) = parent {
                    set_parent(world, entity, Some(parent), KeepTransform::Local)
                        .expect("the parent is live and the prefab entity is new");
                }
                node_entities.push(entity);
                spawned.push(entity);
            }
            SceneNode::Model(instance) => {
                let source = MarkerSource {
                    file: MarkerFile::Prefab(prepared.path.clone()),
                    node: node.path,
                };
                let tree = spawn_prepared_model(
                    world,
                    models.get(&instance.model),
                    instance,
                    parent,
                    Some(source),
                );
                node_entities.push(tree[0]);
                spawned.extend(tree);
            }
            SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
        }
    }
    apply_root_changes(world, spawned[0], instance);
    world.insert_component(
        spawned[0],
        PrefabInstance {
            path: prepared.path.as_str().to_owned(),
        },
    );
    prepared.attachments.attach(world, &starts, spawned, parent)
}

fn apply_root_changes(world: &mut World, root: Entity, instance: &PrefabInstanceNode) {
    if let Some(name) = &instance.name {
        world.insert_component(root, Name(name.clone()));
    }
    if let Some(tag) = &instance.tag {
        world.insert_component(root, Tag(tag.clone()));
    }
    match instance.hidden {
        Some(true) => {
            world.insert_component(root, crate::Hidden);
        }
        Some(false) => {
            world.remove_component::<crate::Hidden>(root);
        }
        None => {}
    }
    if let Some(patch) = instance.transform2d.filter(|patch| !patch.is_empty()) {
        let original = world
            .get_component::<Transform2D>(root)
            .copied()
            .unwrap_or_default();
        world.insert_component(root, patch.apply(original));
    }
    if let Some(patch) = instance.transform3d.filter(|patch| !patch.is_empty()) {
        let original = world
            .get_component::<Transform3D>(root)
            .copied()
            .unwrap_or_default();
        world.insert_component(root, patch.apply(original));
    }
    if let Some(scripts) = world.get_component_mut::<ScriptComponents>(root) {
        for script in &mut scripts.0 {
            if let Some(props) = instance.props.get(&script.component) {
                script.props.extend(props.clone());
            }
        }
    }
}
