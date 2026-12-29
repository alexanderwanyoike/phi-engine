use phi_core::Vec3;
use phi_scene::{mirrored_rotation, Joint, JointKind, JointPose};
use rapier3d::dynamics::{GenericJoint, GenericJointBuilder, JointAxesMask, JointAxis};
use rapier3d::math::{Pose, Rotation};

use super::compound_transforms::BodyStretch;
use super::rapier_math::vector;

/// The joint point and the free axis in the space of the body, which has no scale. The x axis of
/// the frame is the free axis.
pub(crate) fn own_frame(joint: &Joint, stretch: BodyStretch) -> Pose {
    let axis = match joint.kind {
        JointKind::Fixed => Vec3::X,
        JointKind::Slider { axis, .. } => stretch.direction(axis),
        // A mirror changes the side of a turn, so the axis of a turn is not a direction.
        JointKind::Hinge { axis, .. } | JointKind::Ball { axis, .. } => {
            stretch.direction(axis) * stretch.signs().element_product()
        }
    };
    Pose::from_parts(
        vector(stretch.point(joint.anchor)),
        Rotation::from_rotation_arc(vector(Vec3::X), vector(axis.normalize_or(Vec3::X))),
    )
}

/// The change of the free angle or distance in the world for one unit of its limits.
pub(crate) fn limit_unit(joint: &Joint, stretch: BodyStretch) -> f32 {
    match joint.kind {
        JointKind::Slider { axis, .. } => stretch.direction(axis.normalize_or(Vec3::X)).length(),
        _ => 1.0,
    }
}

/// The pose of a joined body in the space of the other body, which has no scale.
pub(crate) fn joined_pose(pose: JointPose, other: BodyStretch) -> Option<Pose> {
    match pose {
        JointPose::In2D { .. } => None,
        JointPose::In3D { position, rotation } => Some(Pose::from_parts(
            vector(other.point(position)),
            Rotation::from_array(mirrored_rotation(other.signs(), rotation).to_array()),
        )),
    }
}

/// The frame of the joint on the other body, from the frame of the body at rest and now. Rapier
/// removes an error on a locked axis in one step and gives the bodies its speed. So each locked
/// axis takes the pose of now, and the free axes take their zero from the rest pose.
pub(crate) fn locked_frame(kind: &JointKind, rest: Pose, now: Pose) -> Pose {
    let (rest_axis, axis) = (
        rest.rotation * vector(Vec3::X),
        now.rotation * vector(Vec3::X),
    );
    match kind {
        JointKind::Fixed => now,
        JointKind::Hinge { .. } => Pose::from_parts(
            now.translation,
            Rotation::from_rotation_arc(rest_axis, axis) * rest.rotation,
        ),
        JointKind::Ball { .. } => Pose::from_parts(now.translation, rest.rotation),
        JointKind::Slider { .. } => {
            let slid = (now.translation - rest.translation).dot(axis);
            Pose::from_parts(now.translation - axis * slid, now.rotation)
        }
    }
}

/// `frames` are the frames of the joint on the other body and on its own body. `None` if this
/// world has no such joint.
pub(crate) fn rapier_joint(
    kind: &JointKind,
    frames: [Pose; 2],
    limit_unit: f32,
) -> Option<GenericJoint> {
    let radians = |[min, max]: [f32; 2]| [min.to_radians(), max.to_radians()];
    let (locked, limits) = match *kind {
        JointKind::Fixed => (JointAxesMask::LOCKED_FIXED_AXES, None),
        JointKind::Hinge { limits_degrees, .. } => (
            JointAxesMask::LOCKED_REVOLUTE_AXES,
            limits_degrees.map(|limits| (JointAxis::AngX, radians(limits))),
        ),
        JointKind::Ball { twist_degrees, .. } => (
            JointAxesMask::LOCKED_SPHERICAL_AXES,
            twist_degrees.map(|limits| (JointAxis::AngX, radians(limits))),
        ),
        JointKind::Slider { limits, .. } => (
            JointAxesMask::LOCKED_PRISMATIC_AXES,
            limits.map(|limits| (JointAxis::LinX, limits.map(|limit| limit * limit_unit))),
        ),
    };
    let mut joint = GenericJointBuilder::new(locked)
        .local_frame1(frames[0])
        .local_frame2(frames[1])
        .contacts_enabled(false);
    if let Some((axis, limits)) = limits {
        joint = joint.limits(axis, limits);
    }
    if let JointKind::Ball {
        swing_degrees: Some(swing),
        ..
    } = *kind
    {
        // Two coupled axes give a cone. With a smallest angle of 0, Rapier 0.36.1 locks one
        // direction of a joint that starts at exactly 0.
        joint = joint
            .coupled_axes(JointAxesMask::ANG_Y | JointAxesMask::ANG_Z)
            .limits(JointAxis::AngY, [-1.0, swing.to_radians()]);
    }
    Some(joint.build())
}

/// The kind with limits that also contain `relative`, the rotation of the frame on the own body
/// in the frame on the other body at the pose of a drive. A limit that fights a drive would
/// change the motion that the drive follows. The angles are the angles that Rapier 0.36.1 limits.
pub(crate) fn widened(kind: &JointKind, relative: Rotation) -> JointKind {
    let [x, _, _, w] = relative.to_array();
    let (x, w) = if w < 0.0 { (-x, -w) } else { (x, w) };
    let twist = (2.0 * x.atan2(w)).to_degrees();
    let contain = |[min, max]: [f32; 2]| [min.min(twist), max.max(twist)];
    match *kind {
        JointKind::Hinge {
            axis,
            limits_degrees,
        } => JointKind::Hinge {
            axis,
            limits_degrees: limits_degrees.map(contain),
        },
        JointKind::Ball {
            axis,
            swing_degrees,
            twist_degrees,
        } => {
            let x_axis = vector(Vec3::X);
            let swing = (relative * x_axis).angle_between(x_axis).to_degrees();
            JointKind::Ball {
                axis,
                swing_degrees: swing_degrees.map(|limit| limit.max(swing)),
                twist_degrees: twist_degrees.map(contain),
            }
        }
        other => other,
    }
}
