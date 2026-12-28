use std::collections::HashMap;

use phi_core::World;
use phi_names::nearest_name;

use crate::model_placement_node::{first_bone, model_placement_nodes, ModelPlacementNode};
use crate::physics::RIG_FIELD;
use crate::prepared_models::PreparedModel;
use crate::{CollisionLayerNames, ModelInstanceNode, RagdollsEnabled, ScenePhysicsError};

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
    let default_layers = CollisionLayerNames::default();
    let layers = world
        .get_resource::<CollisionLayerNames>()
        .unwrap_or(&default_layers);
    rig.check_fields(path, layers)?;
    let nodes = model_placement_nodes(prepared, instance, None);
    let mut parts = HashMap::new();
    for (index, part) in rig.parts.iter().enumerate() {
        let field = format!("{RIG_FIELD}.parts[{index}].bone");
        let Some(bone) = first_bone(&nodes, &part.bone) else {
            let message = format!(
                "{} has no bone {}.{}",
                instance.model,
                part.bone,
                nearest_bone(&nodes, &part.bone)
                    .map(|name| format!(" Did you mean {name}?"))
                    .unwrap_or_default()
            );
            return Err(ScenePhysicsError::new(path, field, message));
        };
        if let Some(other) = parts.insert(bone, index) {
            let message = format!("{} already has the part parts[{other}]", part.bone);
            return Err(ScenePhysicsError::new(path, field, message));
        }
    }
    for (index, part) in rig.parts.iter().enumerate() {
        if part.joint.is_none() {
            continue;
        }
        let bone = first_bone(&nodes, &part.bone).expect("each bone of the rig exists");
        let mut above = nodes[bone].parent_index;
        while let Some(node) = above.filter(|node| !parts.contains_key(node)) {
            above = nodes[node].parent_index;
        }
        if above.is_none() {
            return Err(ScenePhysicsError::new(
                path,
                format_args!("{RIG_FIELD}.parts[{index}].joint"),
                format!("{} has no part above it, so it has no joint", part.bone),
            ));
        }
    }
    Ok(())
}

fn nearest_bone<'a>(nodes: &'a [ModelPlacementNode], name: &str) -> Option<&'a str> {
    let names: Vec<&str> = nodes
        .iter()
        .filter(|node| node.source_node)
        .filter_map(|node| node.name.as_deref())
        .collect();
    nearest_name(name, &names)
}
