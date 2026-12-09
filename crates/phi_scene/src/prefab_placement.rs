use crate::model_placement::spawn_prepared_model;
use crate::prepared_meshes::PreparedMeshes;
use crate::prepared_models::PreparedModels;
use phi_asset::AssetPath;
use std::{collections::BTreeSet, sync::Arc};

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use thiserror::Error;

use crate::prefab_component_override::{PrefabComponentOverride, RootPropertyError};
use crate::{
    set_parent, HierarchyError, KeepTransform, ModelInstanceNode, PrefabDocument, PrefabInstance,
    PrefabInstanceNode, PrefabLibrary, PrefabLibraryError, ProjectPath, SceneError, SceneNode,
    ScriptComponents,
};

#[derive(Debug, Error)]
pub enum PrefabPlacementError {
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
}

pub(crate) struct PreparedPrefab {
    path: ProjectPath,
    prefab: Arc<PrefabDocument>,
    components: Vec<PrefabComponentOverride>,
}

impl PreparedPrefab {
    pub(crate) fn model_instances(&self) -> Vec<&ModelInstanceNode> {
        self.prefab.model_instances()
    }

    pub(crate) fn asset_paths(&self) -> BTreeSet<AssetPath> {
        let mut paths = self.prefab.asset_paths();
        paths.extend(
            self.components
                .iter()
                .filter_map(PrefabComponentOverride::asset_paths),
        );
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
    let prepared = prepare_prefab(library, instance)?;
    let meshes = PreparedMeshes::new(world, prepared.asset_paths())?;
    let models = PreparedModels::new(world, prepared.model_instances())?;
    Ok(spawn_prepared_prefab(world, prepared, instance, parent, &meshes, &models)[0])
}

pub(crate) fn prepare_prefab(
    library: &PrefabLibrary,
    instance: &PrefabInstanceNode,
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
    Ok(PreparedPrefab {
        path,
        prefab: Arc::clone(prefab),
        components,
    })
}

pub(crate) fn spawn_prepared_prefab(
    world: &mut World,
    prepared: PreparedPrefab,
    instance: &PrefabInstanceNode,
    parent: Option<Entity>,
    meshes: &PreparedMeshes,
    models: &PreparedModels,
) -> Vec<Entity> {
    let nodes = prepared.prefab.nodes();
    let mut spawned = Vec::new();
    let mut node_entities = Vec::with_capacity(nodes.len());
    for node in nodes {
        let parent = node
            .parent_index
            .map(|index| node_entities[index])
            .or(parent);
        match node.node {
            SceneNode::Entity(node) => {
                let entity = world.spawn();
                node.insert_components(world, entity, meshes);
                if let Some(parent) = parent {
                    set_parent(world, entity, Some(parent), KeepTransform::Local)
                        .expect("the parent is live and the prefab entity is new");
                }
                node_entities.push(entity);
                spawned.push(entity);
            }
            SceneNode::Model(instance) => {
                let tree =
                    spawn_prepared_model(world, models.get(&instance.model), instance, parent);
                node_entities.push(tree[0]);
                spawned.extend(tree);
            }
            SceneNode::Prefab(_) => unreachable!("prefabs cannot hold other prefabs"),
        }
    }
    apply_root_changes(world, spawned[0], instance);
    for component in prepared.components {
        component.insert(world, spawned[0], meshes);
    }
    world.insert_component(
        spawned[0],
        PrefabInstance {
            path: prepared.path.as_str().to_owned(),
        },
    );
    spawned
}

fn apply_root_changes(world: &mut World, root: Entity, instance: &PrefabInstanceNode) {
    if let Some(name) = &instance.name {
        world.insert_component(root, Name(name.clone()));
    }
    if let Some(tag) = &instance.tag {
        world.insert_component(root, Tag(tag.clone()));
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
