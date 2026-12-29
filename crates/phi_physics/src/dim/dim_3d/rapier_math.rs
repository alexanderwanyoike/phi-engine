use phi_core::{Quat, Transform3D, Vec3};
use rapier3d::math::{Pose, Rotation, Vector};

pub(crate) fn vector(value: Vec3) -> Vector {
    Vector::from_array(value.to_array())
}

pub(crate) fn pose(transform: Transform3D) -> Pose {
    Pose::from_parts(
        vector(transform.position),
        Rotation::from_array(transform.rotation.to_array()),
    )
}

pub(crate) fn write_pose(transform: &mut Transform3D, pose: &Pose) {
    transform.position = Vec3::from_array(pose.translation.to_array());
    transform.rotation = Quat::from_array(pose.rotation.to_array());
}

/// The bits of each number of the pose.
pub(crate) fn pose_bits(pose: Pose) -> Vec<u32> {
    let numbers = pose.translation.to_array().into_iter();
    numbers
        .chain(pose.rotation.to_array())
        .map(f32::to_bits)
        .collect()
}
