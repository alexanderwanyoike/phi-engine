use phi_core::{Entity, Quat, Transform3D, Vec3, World};

use super::DriveSpace;
use crate::hierarchy::ancestors;
use crate::world_transform::pose_below_3d_from;

/// The pose of `part` with the local transform `local`, in its `DriveSpace`.
pub fn drive_pose(world: &World, part: Entity, local: &Transform3D) -> Option<(Vec3, Quat)> {
    let space = match DriveSpace::of(world, part)? {
        DriveSpace::Joined(body) => Some(body),
        DriveSpace::World => ancestors(world, part)
            .find(|&above| world.get_component::<Transform3D>(above).is_none()),
    };
    pose_below_3d_from(world, local, part, space)
}
