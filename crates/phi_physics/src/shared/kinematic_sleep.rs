//! The sleep of a kinematic body that stands still.

use super::dim::rapier::dynamics::{RigidBody, RigidBodyActivation, RigidBodyHandle};
use super::dim::RapierWorld;

/// Lets a kinematic body that stands still sleep after the time that Rapier needs.
///
/// Rapier 0.36.1 lets it sleep only with a velocity of exactly 0. It calculates the velocity from
/// the pose and the next pose, and the rounding for two equal poses with a turn can give a small
/// velocity (`RigidBodyPosition::interpolate_velocity`). Rapier then starts its count of the time
/// at rest again in each step. So this counts the time down in the limit of Rapier instead.
/// `RigidBody::sleep` is not an option, because Rapier does not solve the joints of a body that
/// sleeps while the bodies joined to it are awake.
pub(super) fn count_rest(rapier: &mut RapierWorld, handle: RigidBodyHandle, dt: f32) {
    let body = &rapier.bodies[handle];
    let old = body.activation().time_until_sleep;
    let new = if has_velocity_from_rounding(body) {
        (old - dt).max(0.0)
    } else {
        RigidBodyActivation::default_time_until_sleep()
    };
    if new != old {
        rapier.bodies[handle].activation_mut().time_until_sleep = new;
    }
}

/// The velocity is the one of the last step, and the next pose is the one of the coming step. In
/// the first step at rest after a move, the velocity is thus the one of the move.
fn has_velocity_from_rounding(body: &RigidBody) -> bool {
    body.is_kinematic() && body.next_position() == body.position() && body.is_moving()
}
