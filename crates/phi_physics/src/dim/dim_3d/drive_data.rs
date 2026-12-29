use std::f32::consts::TAU;

use phi_core::Vec3;
use phi_scene::JointDrive3D;
use rapier3d::dynamics::{
    GenericJoint, GenericJointBuilder, JointAxesMask, JointAxis, MotorModel, RigidBody,
    RigidBodyHandle,
};
use rapier3d::math::{Matrix, Pose, Rotation, Vector};
use rapier3d::parry::mass_properties::MassProperties;
use rapier3d::pipeline::PhysicsWorld as RapierWorld;

use super::super::drives::{Carried, Motors};
use super::rapier_math::vector;

/// The pose of a drive in the world, for its hidden body.
pub(crate) fn world_pose(drive: &JointDrive3D) -> Option<Pose> {
    Some(Pose::from_parts(
        vector(drive.position),
        Rotation::from_array(drive.rotation.to_array()),
    ))
}

/// A joint with no locked axis and a motor on each driven axis. The target is in `frame1`, so
/// each motor goes to 0. Rapier 0.36.1 takes the angle of a motor from the parts of the
/// quaternion on fixed axes, which is wrong far from 0.
pub(crate) fn drive_joint(motors: &Motors, in_world: bool) -> Option<GenericJoint> {
    // A motor based on acceleration sees only the two bodies of its joint, and not the parts that
    // hang on the driven part. With the carried mass, the frequency and the critical damping are
    // true for the whole chain.
    // With no mass, a force-based motor has no softness and locks its body.
    let is_mass = |carried: f32| carried.is_finite() && carried > 0.0;
    if !(is_mass(motors.carried.mass) && is_mass(motors.carried.inertia)) {
        return None;
    }
    let omega = TAU * motors.frequency;
    let spring = |carried: f32| (carried * omega * omega, 2.0 * carried * omega);
    let (turn_stiffness, turn_damping) = spring(motors.carried.inertia);
    let mut joint = GenericJointBuilder::new(JointAxesMask::empty())
        .local_frame1(motors.frame1)
        .contacts_enabled(false);
    let turns = [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ];
    for (axis, spin) in turns.into_iter().zip(motors.spin.to_array()) {
        joint = joint
            .set_motor(axis, 0.0, spin, turn_stiffness, turn_damping)
            .motor_model(axis, MotorModel::ForceBased);
    }
    if in_world {
        let (stiffness, damping) = spring(motors.carried.mass);
        let moves = [JointAxis::LinX, JointAxis::LinY, JointAxis::LinZ];
        for (axis, lift) in moves.into_iter().zip(motors.lift.to_array()) {
            joint = joint
                .motor_position(axis, lift, stiffness, damping)
                .motor_model(axis, MotorModel::ForceBased);
        }
    }
    Some(joint.build())
}

/// The target of the linear motors of a drive in the world, in the axes of its pose.
pub(crate) fn drive_lift(drive: &JointDrive3D, gravity: Vec3) -> Vec3 {
    // A spring of stiffness m * w^2 sags g / w^2 under the weight of the carried mass, and a
    // soft drive then lets the feet press the floor and the body lean. A target this far up holds
    // the weight. For a strength near the smallest f32 the target is too large for an f32, and
    // such a drive holds nothing.
    let omega = TAU * drive.frequency;
    let lift = drive.rotation.inverse() * (-gravity / (omega * omega));
    if lift.is_finite() {
        lift
    } else {
        Vec3::ZERO
    }
}

/// The turn speed from `old` to `new` in the axes of `new`, in radians per second.
pub(crate) fn drive_spin(old: Pose, new: Pose, dt: f32) -> Vec3 {
    if dt <= 0.0 {
        return Vec3::ZERO;
    }
    let turn = new.rotation * old.rotation.inverse();
    let turn = if turn.w < 0.0 { -turn } else { turn };
    let spin = new.rotation.inverse() * turn.to_scaled_axis() / dt;
    Vec3::from_array(spin.to_array())
}

/// The bits of the mass, the inertia and the centre of mass of a body in its own space.
pub(crate) fn own_mass_bits(body: &RigidBody) -> [u32; 7] {
    let own = &body.mass_properties().local_mprops;
    let [x, y, z] = own.principal_inertia().to_array();
    let [cx, cy, cz] = own.local_com.to_array();
    [own.mass(), x, y, z, cx, cy, cz].map(f32::to_bits)
}

/// The mass of `parts`, and the largest principal value of their inertia around the point
/// `own_frame` on the first part.
pub(crate) fn carried(
    rapier: &mut RapierWorld,
    parts: &[RigidBodyHandle],
    own_frame: Pose,
) -> Carried {
    let total: MassProperties = parts
        .iter()
        .map(|&part| {
            let body = &mut rapier.bodies[part];
            // Rapier computes the mass of a new body only in the step, so a body of this step has
            // none yet.
            body.recompute_mass_properties_from_colliders(&rapier.colliders);
            body.mass_properties()
                .local_mprops
                .transform_by(body.position())
        })
        .sum();
    let anchor = (rapier.bodies[parts[0]].position() * own_frame).translation;
    let offset = total.local_com - anchor;
    let outer = Matrix::from_cols(offset * offset.x, offset * offset.y, offset * offset.z);
    let shift = Matrix::from_diagonal(Vector::splat(offset.length_squared())) - outer;
    let inertia = total.reconstruct_inertia_matrix() + shift * total.mass();
    let around_anchor = MassProperties::with_inertia_matrix(anchor, total.mass(), inertia);
    Carried {
        mass: total.mass(),
        inertia: around_anchor.principal_inertia().max_element(),
    }
}

/// The turn of the target of a drive, in the axes of its part, that holds the weight of `parts`
/// around the joint of the part at `own_frame`. Each part has its pose in the clip.
pub(crate) fn weight_turn(
    rapier: &RapierWorld,
    parts: &[(RigidBodyHandle, Pose)],
    own_frame: Pose,
    carried: Carried,
    frequency: f32,
    gravity: Vec3,
) -> Pose {
    // The turn motors are a spring of stiffness I * w^2, so the weight turns the part by
    // torque / (I * w^2) from its target. A target this far the other way holds the clip pose,
    // as the lift holds the hips.
    let Some(&(_, own)) = parts.first() else {
        return Pose::IDENTITY;
    };
    let anchor = (own * own_frame).translation;
    let torque: Vector = parts
        .iter()
        .map(|&(part, pose)| {
            let body = &rapier.bodies[part];
            let mprops = &body.mass_properties().local_mprops;
            let centre = pose.rotation * mprops.local_com + pose.translation;
            let weight = vector(gravity) * (mprops.mass() * body.gravity_scale());
            (centre - anchor).cross(weight)
        })
        .sum();
    let omega = TAU * frequency;
    let turn = own.rotation.inverse() * torque / (carried.inertia * omega * omega);
    if turn.is_finite() {
        Pose::from_parts(Vector::ZERO, Rotation::from_scaled_axis(-turn))
    } else {
        Pose::IDENTITY
    }
}
