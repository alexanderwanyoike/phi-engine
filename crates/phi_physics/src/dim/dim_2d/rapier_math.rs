use phi_core::{Transform2D, Vec2};
use rapier2d::math::{Pose, Rotation, Vector};

pub(crate) fn vector(value: Vec2) -> Vector {
    Vector::from_array(value.to_array())
}

pub(crate) fn pose(transform: Transform2D) -> Pose {
    Pose::from_parts(
        vector(transform.position),
        Rotation::from_angle(transform.rotation),
    )
}

pub(crate) fn write_pose(transform: &mut Transform2D, pose: &Pose) {
    transform.position = Vec2::from_array(pose.translation.to_array());
    transform.rotation = pose.rotation.angle();
}
