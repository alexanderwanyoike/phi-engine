use phi_core::{Entity, World};

use super::validation::validate_attachment_body;
use super::{RigPart, ScenePhysicsError};
use crate::hierarchy::live_parent;
use crate::imported_model_node::ImportedModelNode;
use crate::{EntityNode, ModelInstance};

/// Refuses the physics that a scene file cannot keep. A model in a file has no physics fields, and
/// an entity on a bone has no body. `changed` has the components of the entity after the change.
pub(crate) fn check_live_model(
    world: &World,
    entity: Entity,
    changed: &EntityNode,
) -> Result<(), ScenePhysicsError> {
    // `refuse_part_change` refused each change of a part before this check.
    if world.get_component::<RigPart>(entity).is_some() {
        return Ok(());
    }
    let place = format!("entity {}", entity.to_u64());
    let is_imported = |entity| world.get_component::<ImportedModelNode>(entity).is_some();
    if is_imported(entity) || world.get_component::<ModelInstance>(entity).is_some() {
        for (field, present) in [
            ("body", changed.body.is_some()),
            ("collider2d", changed.collider2d.is_some()),
            ("collider3d", changed.collider3d.is_some()),
            ("character_body", changed.character_body.is_some()),
        ] {
            if present {
                return Err(ScenePhysicsError::new(
                    &place,
                    field,
                    "the scene file cannot keep the physics of a model. Use an entity above the \
                     model or an entity on one of its bones",
                ));
            }
        }
    } else if live_parent(world, entity).is_some_and(is_imported) {
        validate_attachment_body(
            &place,
            changed.body.is_some(),
            changed.character_body.is_some(),
        )?;
    }
    Ok(())
}
