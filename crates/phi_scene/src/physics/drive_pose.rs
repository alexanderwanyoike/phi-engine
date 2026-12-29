use phi_core::{Entity, Quat, Transform3D, Vec3, World};

use super::{joined_body, Joint};
use crate::hierarchy::ancestors;
use crate::world_transform::pose_below_3d_from;

/// The pose of `part` with the local transform `local`, in the space of its `JointDrive3D`: the
/// joined body for a part with a joint, or the world.
pub fn drive_pose(world: &World, part: Entity, local: &Transform3D) -> Option<(Vec3, Quat)> {
    let space = if world.get_component::<Joint>(part).is_some() {
        Some(joined_body(world, part)?)
    } else {
        ancestors(world, part).find(|&above| world.get_component::<Transform3D>(above).is_none())
    };
    pose_below_3d_from(world, local, part, space)
}
