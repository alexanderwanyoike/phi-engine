use phi_scene::JointDrive3D;
use rapier2d::dynamics::GenericJoint;
use rapier2d::math::Pose;

/// A 2D body has no drive.
pub(crate) fn world_pose(_drive: &JointDrive3D) -> Option<Pose> {
    None
}

/// A 2D body has no drive.
pub(crate) fn drive_joint(_frame1: Pose, _frequency: f32, _in_world: bool) -> Option<GenericJoint> {
    None
}
