use std::sync::Arc;

use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use thiserror::Error;

use crate::prefab_component_override::{PrefabComponentOverride, RootPropertyError};
use crate::prepared_images::PreparedImages;
use crate::{
    set_parent, HierarchyError, KeepTransform, PrefabDocument, PrefabInstance, PrefabInstanceNode,
    PrefabLibrary, PrefabLibraryError, ProjectPath, SceneError, ScriptComponents, SpriteFile,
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
    pub(crate) fn sprite_files(&self) -> impl Iterator<Item = (String, &SpriteFile)> {
        self.prefab
            .nodes()
            .into_iter()
            .enumerate()
            .filter_map(|(index, node)| {
                node.entity.sprite2d.as_ref().map(|sprite| {
                    (
                        format!("prefab {} node[{index}].sprite2d", self.path.as_str()),
                        sprite,
                    )
                })
            })
            .chain(
                self.components
                    .iter()
                    .filter_map(PrefabComponentOverride::sprite_file)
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
        paths.extend(
            self.components
                .iter()
                .filter_map(PrefabComponentOverride::sprite_file)
                .filter_map(|sprite| sprite.image.as_ref())
                .map(|path| path.asset_path().clone()),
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
    let images = PreparedImages::new(world, prepared.sprite_files())?;
    Ok(spawn_prepared_prefab(world, prepared, instance, parent, &images)[0])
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
    let root = prefab.root();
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
    images: &PreparedImages,
) -> Vec<Entity> {
    let nodes = prepared.prefab.nodes();
    let mut spawned = Vec::with_capacity(nodes.len());
    for node in nodes {
        let entity = world.spawn();
        node.entity.insert_components(world, entity, images);
        if let Some(parent) = node.parent_index.map(|index| spawned[index]).or(parent) {
            set_parent(world, entity, Some(parent), KeepTransform::Local)
                .expect("the parent is live and the prefab entity is new");
        }
        spawned.push(entity);
    }
    apply_root_changes(world, spawned[0], instance);
    for component in prepared.components {
        component.insert(world, spawned[0], images);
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
