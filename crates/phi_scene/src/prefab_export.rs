use phi_core::{Entity, World};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::prefab_document::upgrade_prefab_root;
use crate::scene_upgrade::SCENE_VERSION;
use crate::{
    ancestors, descendants, parse_prefab_json, Animator, AnimatorMarkers, MarkerFile,
    PrefabInstance, ProjectPath, SceneError, SceneJsonError, SceneNode,
};

/// Gives the root entity of instance `id` of the prefab at `path`.
///
/// # Errors
///
/// Gives [`SceneError::NotPrefabInstance`] if `id` is not the live root of such an instance.
pub fn prefab_instance(world: &World, path: &ProjectPath, id: u64) -> Result<Entity, SceneError> {
    let entity = Entity::from_u64(id);
    let is_instance = world.is_alive(entity)
        && world
            .get_component::<PrefabInstance>(entity)
            .is_some_and(|instance| instance.path == path.as_str());
    if is_instance {
        Ok(entity)
    } else {
        Err(SceneError::NotPrefabInstance {
            id,
            path: path.as_str().to_owned(),
        })
    }
}

/// The prefab file cannot take the markers of an instance.
#[derive(Debug, Error)]
pub enum PrefabExportError {
    #[error("{path}: {source}")]
    Parse {
        path: String,
        #[source]
        source: SceneJsonError,
    },
    #[error("{path} changed after load: {node} is not model {model}. Load the scene again.")]
    Changed {
        path: String,
        node: String,
        model: String,
    },
}

/// Gives the prefab file `json` of `path` with the live markers of the model members of
/// `instance`. Only the `animator` field of each member changes, and the version becomes the
/// current version, so an older file can hold the field.
///
/// # Errors
///
/// Gives an error if the file does not parse, or if a member's node is no longer its model.
pub fn export_instance_markers(
    world: &World,
    path: &ProjectPath,
    instance: Entity,
    json: &[u8],
) -> Result<Value, PrefabExportError> {
    let document = parse_prefab_json(json).map_err(|source| PrefabExportError::Parse {
        path: path.as_str().to_owned(),
        source,
    })?;
    let mut file: Value =
        serde_json::from_slice(json).expect("a prefab file that parses is valid JSON");
    upgrade_prefab_root(document.version, &mut file["root"]);
    file["version"] = Value::from(SCENE_VERSION);
    let nodes = document.nodes();
    let prefab = MarkerFile::Prefab(path.clone());
    for entity in members(world, instance) {
        let Some(markers) = world.get_component::<AnimatorMarkers>(entity) else {
            continue;
        };
        let Some(source) = markers.source().filter(|source| source.file == prefab) else {
            continue;
        };
        let Some(model) = world
            .get_component::<Animator>(entity)
            .map(|animator| &animator.model)
        else {
            continue;
        };
        let in_file = nodes.iter().any(|node| {
            node.path == source.node
                && matches!(node.node, SceneNode::Model(placed) if placed.model == *model)
        });
        let node = node_mut(&mut file["root"], &source.node).filter(|_| in_file);
        let Some(node) = node else {
            return Err(PrefabExportError::Changed {
                path: path.as_str().to_owned(),
                node: source.node.clone(),
                model: model.to_string(),
            });
        };
        match markers.to_file(model) {
            Some(animator) => {
                let animator = serde_json::to_value(animator).expect("markers serialize to JSON");
                node.insert("animator".to_owned(), animator);
            }
            None => {
                node.remove("animator");
            }
        }
    }
    Ok(file)
}

/// The instance root and its descendants, without the trees of other prefab instances under it.
fn members(world: &World, instance: Entity) -> impl Iterator<Item = Entity> + '_ {
    let in_other_instance = move |entity: Entity| {
        std::iter::once(entity)
            .chain(ancestors(world, entity).take_while(|&ancestor| ancestor != instance))
            .any(|entity| world.get_component::<PrefabInstance>(entity).is_some())
    };
    std::iter::once(instance).chain(
        descendants(world, instance)
            .into_iter()
            .filter(move |&entity| !in_other_instance(entity)),
    )
}

/// The node object at the JSON path `path` of a prefab file, such as `root.children[0]`.
fn node_mut<'a>(root: &'a mut Value, path: &str) -> Option<&'a mut Map<String, Value>> {
    let mut node = root;
    let mut rest = path.strip_prefix("root")?;
    while !rest.is_empty() {
        let (index, tail) = rest.strip_prefix(".children[")?.split_once(']')?;
        node = node
            .get_mut("children")?
            .get_mut(index.parse::<usize>().ok()?)?;
        rest = tail;
    }
    node.as_object_mut()
}
