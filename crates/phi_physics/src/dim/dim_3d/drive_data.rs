use std::f32::consts::TAU;

use phi_scene::JointDrive3D;
use rapier3d::dynamics::{GenericJoint, GenericJointBuilder, JointAxesMask, JointAxis};
use rapier3d::math::{Pose, Rotation};

use super::rapier_math::vector;

/// The pose of a drive in the world, for its hidden body.
pub(crate) fn world_pose(drive: &JointDrive3D) -> Option<Pose> {
    Some(Pose::from_parts(
        vector(drive.position),
        Rotation::from_array(drive.rotation.to_array()),
    ))
}

/// A joint with no locked axis and a motor on each driven axis. The target is in `frame1`, so
/// each motor goes to 0: Rapier 0.36.1 takes the angle of a motor from the parts of the
/// quaternion on fixed axes, which is wrong far from 0.
pub(crate) fn drive_joint(frame1: Pose, frequency: f32, in_world: bool) -> Option<GenericJoint> {
    // The default motor model of Rapier is based on acceleration, so these give critical damping
    // with no regard to the mass.
    let omega = TAU * frequency;
    let (stiffness, damping) = (omega * omega, 2.0 * omega);
    let mut axes = vec![JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ];
    if in_world {
        axes.extend([JointAxis::LinX, JointAxis::LinY, JointAxis::LinZ]);
    }
    let joint = axes.into_iter().fold(
        GenericJointBuilder::new(JointAxesMask::empty())
            .local_frame1(frame1)
            .contacts_enabled(false),
        |joint, axis| joint.motor_position(axis, 0.0, stiffness, damping),
    );
    Some(joint.build())
}
