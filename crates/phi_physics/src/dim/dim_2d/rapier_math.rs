use phi_core::{Transform2D, Vec2};
use rapier2d::math::{Pose, Rotation, Vector};

/// In radians. Below this limit, a turn is no turn. Rapier normalizes the rotation in each step,
/// which moves it by up to 4e-8 radians with no turn, also after many steps. A player cannot see a
/// turn of 1e-4 radians, because it moves a point at 1,000 pixels from the centre by 0.1 pixels.
const UNSEEN_TURN: f32 = 1e-4;

pub(crate) fn vector(value: Vec2) -> Vector {
    Vector::from_array(value.to_array())
}

pub(crate) fn pose(transform: Transform2D) -> Pose {
    Pose::from_parts(
        vector(transform.position),
        Rotation::from_angle(transform.rotation),
    )
}

/// Rapier has no angle, only its direction. So the angle of the game stays until a real turn, for
/// example 3 pi / 2, and not -pi / 2.
pub(crate) fn write_pose(transform: &mut Transform2D, pose: &Pose) {
    transform.position = Vec2::from_array(pose.translation.to_array());
    // The base is the angle that stays, so a slow turn adds up until it is above the limit.
    let turn = pose.rotation * Rotation::from_angle(transform.rotation).inverse();
    if turn.angle().abs() > UNSEEN_TURN {
        transform.rotation = pose.rotation.angle();
    }
}

/// The bits of each number of the pose.
pub(crate) fn pose_bits(pose: Pose) -> Vec<u32> {
    let numbers = pose.translation.to_array().into_iter();
    numbers
        .chain([pose.rotation.cos(), pose.rotation.sin()])
        .map(f32::to_bits)
        .collect()
}
