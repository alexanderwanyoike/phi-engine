use phi_core::{Entity, World};

use super::{physics_dimension, Joint, JointFile, PhysicsDimension};

/// The `joint` field of a live entity.
pub(crate) fn live_joint_file(world: &World, entity: Entity) -> Option<JointFile> {
    let joint = world.get_component::<Joint>(entity)?;
    let dimension = physics_dimension(world, entity).unwrap_or(PhysicsDimension::Three);
    Some(joint.to_file(dimension, None))
}
