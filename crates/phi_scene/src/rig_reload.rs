use std::convert::Infallible;

use phi_core::{Entity, World};

use crate::prepared_models::PreparedModels;
use crate::rig_check::check_rig;
use crate::scene_nodes::visit_scene_nodes;
use crate::set_physics_rig::replace_rig;
use crate::{
    MarkerFile, ModelInstance, ModelInstanceNode, PhysicsRig, PrefabDocument, PrefabLibrary,
    ProjectPath, SceneDocument, SceneError, SceneNode,
};

/// Gives each live rig of the prefab `path` the `physics_rig` of its node in the saved `prefab`,
/// and puts a new `PrefabLibrary` with the new rigs into the world. Gives the number of live rigs
/// that changed.
///
/// # Errors
/// Gives the first error of the checks of a load. Then no rig changes.
pub fn reload_prefab_rigs(
    world: &mut World,
    path: &ProjectPath,
    prefab: &PrefabDocument,
) -> Result<usize, SceneError> {
    let nodes: Vec<(String, ModelInstanceNode)> = prefab
        .nodes()
        .into_iter()
        .filter_map(|node| match node.node {
            SceneNode::Model(instance) => Some((node.path, instance.clone())),
            SceneNode::Entity(_) | SceneNode::Prefab(_) => None,
        })
        .collect();
    let library = world
        .get_resource::<PrefabLibrary>()
        .and_then(|library| library.with_rigs_of(path, prefab));
    reload(world, &MarkerFile::Prefab(path.clone()), &nodes, library)
}

/// Gives each live rig of the current scene the `physics_rig` of its node in the saved `scene`.
/// Gives the number of rigs that changed.
///
/// # Errors
/// Gives the first error of the checks of a load. Then no rig changes.
pub fn reload_scene_rigs(world: &mut World, scene: &SceneDocument) -> Result<usize, SceneError> {
    let mut nodes = Vec::new();
    let Ok(()) = visit_scene_nodes(&scene.entities, "entities", |node, path| {
        if let SceneNode::Model(instance) = node {
            nodes.push((path.to_owned(), instance.clone()));
        }
        Ok::<(), Infallible>(())
    });
    reload(world, &MarkerFile::Scene, &nodes, None)
}

/// A live model keeps its rig when its node moved, has another model or has no `physics_rig`,
/// because the other fields of the file do not reload. A new `library` makes all rigs of the file
/// need the checks, because the next spawn has them also with no live model.
fn reload(
    world: &mut World,
    file: &MarkerFile,
    nodes: &[(String, ModelInstanceNode)],
    library: Option<PrefabLibrary>,
) -> Result<usize, SceneError> {
    let mut changes: Vec<(Entity, &ModelInstanceNode)> = Vec::new();
    for (model, rig) in world.query::<PhysicsRig>() {
        let Some(source) = rig.source.as_ref().filter(|source| source.file == *file) else {
            continue;
        };
        let Some((_, node)) = nodes.iter().find(|(path, _)| *path == source.node) else {
            continue;
        };
        let same_model = world
            .get_component::<ModelInstance>(model)
            .is_some_and(|instance| instance.path == node.model);
        if same_model
            && node
                .physics_rig
                .as_ref()
                .is_some_and(|new| *new != rig.file)
        {
            changes.push((model, node));
        }
    }
    let checked: Vec<&(String, ModelInstanceNode)> = nodes
        .iter()
        .filter(|(_, node)| {
            node.physics_rig.is_some()
                && (library.is_some()
                    || changes
                        .iter()
                        .any(|&(_, change)| std::ptr::eq(change, node)))
        })
        .collect();
    if checked.is_empty() {
        return Ok(0);
    }
    let prepared = PreparedModels::new(world, checked.iter().map(|(_, node)| node))?;
    for (path, node) in &checked {
        check_rig(world, node, prepared.get(&node.model), path)?;
    }
    for &(model, node) in &changes {
        let rig = node.physics_rig.clone().expect("a change has a new rig");
        replace_rig(world, model, rig);
    }
    if let Some(library) = library {
        world.insert_resource(library);
    }
    Ok(changes.len())
}
