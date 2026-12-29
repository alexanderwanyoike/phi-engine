use phi_core::{Entity, World};

use super::ScenePhysicsError;
use crate::imported_model_node::ImportedModelNode;

/// Marks a bone with a part of a physics rig. `model` is the root of its model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigPart {
    pub model: Entity,
    /// In kilograms. The physics world gives this mass to the collider of the part at each scale,
    /// so a part keeps its mass when the scale of its model changes.
    pub mass: f32,
}

/// The rig owns the physics of its parts, and the scene file keeps only the `physics_rig` field.
/// So scripts, RPC and MCP cannot change the physics of a part. A script sends the values of a new
/// prefab back with no change, so only a change is an error.
pub(crate) fn refuse_part_change(
    world: &World,
    entity: Entity,
    field: &str,
    changes: bool,
) -> Result<(), ScenePhysicsError> {
    if !changes || world.get_component::<RigPart>(entity).is_none() {
        return Ok(());
    }
    let bone = world
        .get_component::<ImportedModelNode>(entity)
        .and_then(|node| node.bone_name.as_deref())
        .unwrap_or_default();
    let place = format!("entity {}", entity.to_u64());
    Err(ScenePhysicsError::new(
        &place,
        field,
        format!(
            "{place} is the part {bone} of a physics rig. Change the physics_rig field of its \
             model."
        ),
    ))
}
