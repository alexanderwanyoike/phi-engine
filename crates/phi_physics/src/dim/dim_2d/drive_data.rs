use phi_core::Vec3;
use phi_scene::JointDrive3D;
use rapier2d::dynamics::{GenericJoint, RigidBody, RigidBodyHandle};
use rapier2d::math::Pose;
use rapier2d::pipeline::PhysicsWorld as RapierWorld;

use super::super::drives::{Carried, Motors};
use super::Vect;

/// A 2D body has no drive.
pub(crate) fn world_pose(_drive: &JointDrive3D) -> Option<Pose> {
    None
}

/// A 2D body has no drive.
pub(crate) fn drive_joint(_motors: &Motors, _in_world: bool) -> Option<GenericJoint> {
    None
}

/// A 2D body has no drive.
pub(crate) fn drive_lift(_drive: &JointDrive3D, _gravity: Vect) -> Vec3 {
    Vec3::ZERO
}

/// A 2D body has no drive.
pub(crate) fn drive_spin(_old: Pose, _new: Pose, _dt: f32) -> Vec3 {
    Vec3::ZERO
}

/// A 2D body has no drive.
pub(crate) fn own_mass_bits(_body: &RigidBody) -> [u32; 0] {
    []
}

/// A 2D body has no drive.
pub(crate) fn carried(
    _rapier: &mut RapierWorld,
    _parts: &[RigidBodyHandle],
    _own_frame: Pose,
) -> Carried {
    Carried::default()
}

/// A 2D body has no drive.
pub(crate) fn weight_turn(
    _rapier: &RapierWorld,
    _parts: &[(RigidBodyHandle, Pose)],
    _own_frame: Pose,
    _carried: Carried,
    _frequency: f32,
    _gravity: Vect,
) -> Pose {
    Pose::IDENTITY
}
