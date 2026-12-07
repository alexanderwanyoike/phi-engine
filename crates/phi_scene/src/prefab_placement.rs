use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use thiserror::Error;

use crate::{
    set_parent, KeepTransform, PrefabDocument, PrefabInstance, PrefabInstanceNode, PrefabLibrary,
    PrefabLibraryError, ProjectPath, SceneError, ScriptComponents,
};

#[derive(Debug, Error)]
pub enum PrefabPlacementError {
    #[error("cannot place prefab {path}: {source}")]
    Lookup {
        path: String,
        #[source]
        source: PrefabLibraryError,
    },
    #[error("prefab {path} has no script component {component} on its root")]
    UnknownRootComponent { path: String, component: String },
    #[error("the root rotation of prefab placement {0} must be finite and not zero")]
    InvalidRootRotation(String),
    #[error("the prefab parent {0} does not exist")]
    MissingParent(u64),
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
        return Err(PrefabPlacementError::MissingParent(parent.to_u64()).into());
    }
    let (path, prefab) = resolve_prefab(library, instance)?;
    Ok(spawn_resolved_prefab(world, path, prefab, instance, parent)[0])
}

pub(crate) fn resolve_prefab<'a>(
    library: &'a PrefabLibrary,
    instance: &PrefabInstanceNode,
) -> Result<(ProjectPath, &'a PrefabDocument), PrefabPlacementError> {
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
    for component in instance.props.keys() {
        if !prefab
            .root()
            .scripts
            .iter()
            .any(|script| script.component == *component)
        {
            return Err(PrefabPlacementError::UnknownRootComponent {
                path: path.as_str().to_owned(),
                component: component.clone(),
            });
        }
    }
    Ok((path, prefab))
}

pub(crate) fn spawn_resolved_prefab(
    world: &mut World,
    path: ProjectPath,
    prefab: &PrefabDocument,
    instance: &PrefabInstanceNode,
    parent: Option<Entity>,
) -> Vec<Entity> {
    let nodes = prefab.nodes();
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
    world.insert_component(
        spawned[0],
        PrefabInstance {
            path: path.as_str().to_owned(),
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
