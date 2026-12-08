use std::sync::Arc;

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use thiserror::Error;

use crate::physics::validate_physics_dimensions;
use crate::prefab_component_override::{PrefabComponentOverride, RootPropertyError};
use crate::{
    set_parent, CollisionLayerNames, HierarchyError, KeepTransform, PrefabDocument, PrefabInstance,
    PrefabInstanceNode, PrefabLibrary, PrefabLibraryError, ProjectPath, SceneError,
    ScenePhysicsError, ScriptComponents,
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
    components: Vec<PrefabComponentOverride>,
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
    let prepared = prepare_prefab(library, instance, Some(layers))?;
    Ok(spawn_prepared_prefab(world, prepared, instance, parent)[0])
}

pub(crate) fn prepare_prefab(
    library: &PrefabLibrary,
    instance: &PrefabInstanceNode,
    layers: Option<&CollisionLayerNames>,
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
    let root = prefab.root();
    let physics_error = |source| PrefabPlacementError::Physics {
        path: path.as_str().to_owned(),
        source: Box::new(source),
    };
    if let Some(layers) = layers {
        prefab.validate_physics(layers).map_err(physics_error)?;
    }
    validate_physics_dimensions(
        root,
        "root",
        root.transform2d.is_some() || instance.transform2d.is_some_and(|patch| !patch.is_empty()),
        root.transform3d.is_some() || instance.transform3d.is_some_and(|patch| !patch.is_empty()),
    )
    .map_err(physics_error)?;
    let mut components = Vec::new();
    for (component, props) in &instance.props {
        let engine = PrefabComponentOverride::read(root, component, props).map_err(|source| {
            PrefabPlacementError::InvalidRootProperty {
                path: path.as_str().to_owned(),
                component: component.clone(),
                source,
            }
        })?;
        let script = root
            .scripts
            .iter()
            .any(|script| script.component == *component);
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
) -> Vec<Entity> {
    let nodes = prepared.prefab.nodes();
    let mut spawned = Vec::with_capacity(nodes.len());
    for node in nodes {
        let entity = world.spawn();
        node.entity.insert_components(world, entity);
        if let Some(parent) = node.parent_index.map(|index| spawned[index]).or(parent) {
            set_parent(world, entity, Some(parent), KeepTransform::Local)
                .expect("the parent is live and the prefab entity is new");
        }
        spawned.push(entity);
    }
    apply_root_changes(world, spawned[0], instance);
    for component in prepared.components {
        component.insert(world, spawned[0]);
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
