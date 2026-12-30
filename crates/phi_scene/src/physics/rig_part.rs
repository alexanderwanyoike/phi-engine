use phi_core::{Entity, World};

use super::{RigCloth, ScenePhysicsError};
use crate::imported_model_node::ImportedModelNode;

/// Marks a bone with a part of a physics rig. `model` is the root of its model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigPart {
    pub model: Entity,
    /// In kilograms. The physics world gives this mass to the collider of the part at each scale,
    /// so a part keeps its mass when the scale of its model changes.
    pub mass: f32,
}

/// The rig owns the physics of its parts and moves the free bones of its cloth, and the scene file
/// keeps only the `physics_rig` field. So scripts, RPC and MCP cannot change the physics of such a
/// bone. Call it only for a change, because a script sends the values of a new prefab back with no
/// change.
pub(crate) fn refuse_part_change(
    world: &World,
    entity: Entity,
    field: &str,
) -> Result<(), ScenePhysicsError> {
    let node = world.get_component::<ImportedModelNode>(entity);
    let bone = node
        .and_then(|node| node.bone_name.as_deref())
        .unwrap_or_default();
    let owner = if world.get_component::<RigPart>(entity).is_some() {
        format!("the part {bone} of a physics rig")
    } else if let Some(piece) =
        node.and_then(|node| cloth_of_free_bone(world, node.model_root, entity))
    {
        format!("the free bone {bone} of the cloth {piece}, and the cloth moves it")
    } else {
        return Ok(());
    };
    let place = format!("entity {}", entity.to_u64());
    Err(ScenePhysicsError::new(
        &place,
        field,
        format!("{place} is {owner}. Change the physics_rig field of its model."),
    ))
}

/// The name of the piece of cloth that moves `bone`.
fn cloth_of_free_bone(world: &World, model: Entity, bone: Entity) -> Option<&str> {
    let cloth = world.get_component::<RigCloth>(model)?;
    cloth
        .pieces
        .iter()
        .find(|piece| piece.bones[piece.pinned_bones()..].contains(&bone))
        .map(|piece| piece.file.name.as_str())
}
