use phi_core::{Entity, World};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::prefab_document::upgrade_prefab_root;
use crate::scene_upgrade::SCENE_VERSION;
use crate::{
    descendants, parse_prefab_json, AnimatorMarkers, MarkerFile, PrefabInstance, ProjectPath,
    SceneError, SceneJsonError, SceneNode,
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
}

/// Gives the prefab file `json` of `path` with the live markers of the model members of
/// `instance`. Only the `animator` field of each member changes, and the version becomes the
/// current version, so an older file can hold the field.
///
/// # Errors
///
/// Gives an error if the file does not parse.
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
    let members = std::iter::once(instance).chain(descendants(world, instance));
    for entity in members {
        let Some(markers) = world.get_component::<AnimatorMarkers>(entity) else {
            continue;
        };
        let Some(source) = markers.source().filter(|source| source.file == prefab) else {
            continue;
        };
        let model = nodes.iter().find_map(|node| match node.node {
            SceneNode::Model(model) if node.path == source.node => Some(&model.model),
            _ => None,
        });
        let (Some(model), Some(node)) = (model, node_mut(&mut file["root"], &source.node)) else {
            continue;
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
