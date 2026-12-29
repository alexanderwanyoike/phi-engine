use phi_core::{Entity, World};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::prefab_document::upgrade_prefab_root;
use crate::scene_upgrade::SCENE_VERSION;
use crate::{
    ancestors, descendants, parse_prefab_json, Animator, AnimatorMarkers, JsonFileError,
    MarkerFile, MarkerSource, ModelInstance, ModelInstanceNode, ModelPath, PhysicsRig,
    PrefabInstance, PrefabNode, ProjectPath, SceneError, SceneNode,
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
        source: JsonFileError,
    },
    #[error("{path} changed after load: {node} is not model {model}. Load the scene again.")]
    Changed {
        path: String,
        node: String,
        model: String,
    },
}

/// Gives the prefab file `json` of `path` with the live markers and physics rigs of the model
/// members of `instance`. Only the `animator` field and a changed `physics_rig` field of each
/// member change, and the version becomes the current version, so an older file can hold the
/// fields.
///
/// # Errors
///
/// Gives an error if the file does not parse, or if a member's node is no longer its model.
pub fn export_prefab_instance(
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
        if let (Some(markers), Some(animator)) = (
            world.get_component::<AnimatorMarkers>(entity),
            world.get_component::<Animator>(entity),
        ) {
            if let Some(source) = markers.source().filter(|source| source.file == prefab) {
                let (_, node) = placed_node(&mut file, &nodes, path, source, &animator.model)?;
                match markers.to_file(&animator.model) {
                    Some(animator) => {
                        let animator =
                            serde_json::to_value(animator).expect("markers serialize to JSON");
                        node.insert("animator".to_owned(), animator);
                    }
                    None => {
                        node.remove("animator");
                    }
                }
            }
        }
        if let (Some(rig), Some(instance)) = (
            world.get_component::<PhysicsRig>(entity),
            world.get_component::<ModelInstance>(entity),
        ) {
            if let Some(source) = rig.source.as_ref().filter(|source| source.file == prefab) {
                let (placed, node) = placed_node(&mut file, &nodes, path, source, &instance.path)?;
                // A rig with no change keeps the text of the file, such as 0.1 in place of the
                // f32 0.10000000149011612.
                if placed.physics_rig.as_ref() != Some(&rig.file) {
                    let rig = serde_json::to_value(&rig.file).expect("a rig serializes to JSON");
                    node.insert("physics_rig".to_owned(), rig);
                }
            }
        }
    }
    Ok(file)
}

/// The model node of `source` in the file and in its JSON, if it still places `model`.
fn placed_node<'a, 'b>(
    file: &'a mut Value,
    nodes: &'b [PrefabNode<'b>],
    path: &ProjectPath,
    source: &MarkerSource,
    model: &ModelPath,
) -> Result<(&'b ModelInstanceNode, &'a mut Map<String, Value>), PrefabExportError> {
    let placed = nodes.iter().find_map(|node| match node.node {
        SceneNode::Model(placed) if node.path == source.node && placed.model == *model => {
            Some(placed)
        }
        _ => None,
    });
    match (placed, node_mut(&mut file["root"], &source.node)) {
        (Some(placed), Some(node)) => Ok((placed, node)),
        _ => Err(PrefabExportError::Changed {
            path: path.as_str().to_owned(),
            node: source.node.clone(),
            model: model.to_string(),
        }),
    }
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
