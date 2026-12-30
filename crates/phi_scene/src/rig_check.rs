use std::collections::HashMap;

use phi_core::World;
use phi_names::nearest_name;

use crate::model_placement_node::{first_bone, model_placement_nodes, ModelPlacementNode};
use crate::physics::{rig_field, RIG_FIELD};
use crate::prepared_models::PreparedModel;
use crate::rig_cloth_check::check_cloth_bones;
use crate::{
    ClothEnabled, CollisionLayerNames, ModelInstanceNode, RagdollsEnabled, ScenePhysicsError,
};

/// Checks the `physics_rig` field of the placement at `path` with its loaded model, before any
/// entity of the scene or prefab exists.
pub(crate) fn check_rig(
    world: &World,
    instance: &ModelInstanceNode,
    prepared: &PreparedModel,
    path: &str,
) -> Result<(), ScenePhysicsError> {
    let Some(rig) = &instance.physics_rig else {
        return Ok(());
    };
    if !rig.parts.is_empty() && world.get_resource::<RagdollsEnabled>().is_none() {
        return Err(ScenePhysicsError::new(
            path,
            RIG_FIELD,
            "ragdolls are off. Set ragdoll = true in [plugins] of phi.toml.",
        ));
    }
    if !rig.cloth.is_empty() && world.get_resource::<ClothEnabled>().is_none() {
        return Err(ScenePhysicsError::new(
            path,
            rig_field("cloth"),
            "cloth is off. Set cloth = true in [plugins] of phi.toml.",
        ));
    }
    let default_layers = CollisionLayerNames::default();
    let layers = world
        .get_resource::<CollisionLayerNames>()
        .unwrap_or(&default_layers);
    rig.check_fields(path, layers)?;
    let nodes = model_placement_nodes(prepared, instance, None);
    let mut parts = HashMap::new();
    let mut bones = Vec::with_capacity(rig.parts.len());
    for (index, part) in rig.parts.iter().enumerate() {
        let field = rig_field(format_args!("parts[{index}].bone"));
        let bone = find_bone(instance, &nodes, &part.bone, path, &field)?;
        if let Some(other) = parts.insert(bone, index) {
            let message = format!("{} already has the part parts[{other}]", part.bone);
            return Err(ScenePhysicsError::new(path, field, message));
        }
        bones.push(bone);
    }
    for (index, (part, &bone)) in rig.parts.iter().zip(&bones).enumerate() {
        if part.joint.is_none() {
            continue;
        }
        let mut above = nodes[bone].parent_index;
        while let Some(node) = above.filter(|node| !parts.contains_key(node)) {
            above = nodes[node].parent_index;
        }
        if above.is_none() {
            return Err(ScenePhysicsError::new(
                path,
                rig_field(format_args!("parts[{index}].joint")),
                format!("{} has no part above it, so it has no joint", part.bone),
            ));
        }
    }
    check_cloth_bones(instance, rig, &nodes, &parts, path)
}

/// The index of the bone `name`, or the error of the field with the nearest bone name.
pub(crate) fn find_bone(
    instance: &ModelInstanceNode,
    nodes: &[ModelPlacementNode],
    name: &str,
    path: &str,
    field: &str,
) -> Result<usize, ScenePhysicsError> {
    first_bone(nodes, name).ok_or_else(|| {
        let message = format!(
            "{} has no bone {name}.{}",
            instance.model,
            nearest_bone(nodes, name)
                .map(|nearest| format!(" Did you mean {nearest}?"))
                .unwrap_or_default()
        );
        ScenePhysicsError::new(path, field, message)
    })
}

fn nearest_bone<'a>(nodes: &'a [ModelPlacementNode], name: &str) -> Option<&'a str> {
    let names: Vec<&str> = nodes
        .iter()
        .filter(|node| node.source_node)
        .filter_map(|node| node.name.as_deref())
        .collect();
    nearest_name(name, &names)
}
