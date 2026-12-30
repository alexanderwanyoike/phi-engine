use phi_scene::{mirrored_angle, Joint, JointKind, JointPose};
use rapier2d::dynamics::{GenericJoint, GenericJointBuilder, JointAxesMask, JointAxis};
use rapier2d::math::{Pose, Rotation, Vector};

use super::compound_transforms::BodyStretch;
use super::rapier_math::vector;

/// The joint point and the free axis of a slider in the space of the body, which has no scale. The
/// x axis of the frame is the free axis.
pub(crate) fn own_frame(joint: &Joint, stretch: BodyStretch) -> Pose {
    let rotation = match joint.kind {
        JointKind::Slider { axis, .. } => {
            Rotation::from_angle(stretch.direction(axis.truncate()).to_angle())
        }
        _ => Rotation::IDENTITY,
    };
    Pose::from_parts(vector(stretch.point(joint.anchor.truncate())), rotation)
}

/// The change of the free angle or distance in the world for one unit of its limits. A mirror
/// changes the side of a turn, and a 2D hinge has no axis that can turn around.
pub(crate) fn limit_unit(joint: &Joint, stretch: BodyStretch) -> f32 {
    match joint.kind {
        JointKind::Slider { axis, .. } => stretch
            .direction(axis.truncate().normalize_or(phi_core::Vec2::X))
            .length(),
        _ => stretch.signs().element_product(),
    }
}

/// The pose of a joined body in the space of the other body, which has no scale.
pub(crate) fn joined_pose(pose: JointPose, other: BodyStretch) -> Option<Pose> {
    match pose {
        JointPose::In2D { position, rotation } => Some(Pose::from_parts(
            vector(other.point(position)),
            Rotation::from_angle(mirrored_angle(other.signs(), rotation)),
        )),
        JointPose::In3D { .. } => None,
    }
}

/// The frame of the joint on the other body. The 3D function gives the reason.
pub(crate) fn locked_frame(kind: &JointKind, rest: Pose, now: Pose) -> Pose {
    match kind {
        JointKind::Fixed => now,
        JointKind::Hinge { .. } | JointKind::Ball { .. } => {
            Pose::from_parts(now.translation, rest.rotation)
        }
        JointKind::Slider { .. } => {
            let axis = now.rotation * Vector::X;
            let slid = (now.translation - rest.translation).dot(axis);
            Pose::from_parts(now.translation - axis * slid, now.rotation)
        }
    }
}

/// `frames` are the frames of the joint on the other body and on its own body. `None` for a ball,
/// which only Rust code can give to a 2D body.
pub(crate) fn rapier_joint(
    kind: &JointKind,
    frames: [Pose; 2],
    limit_unit: f32,
) -> Option<GenericJoint> {
    let (locked, limits) = match *kind {
        JointKind::Fixed => (JointAxesMask::LOCKED_FIXED_AXES, None),
        JointKind::Hinge { limits_degrees, .. } => (
            JointAxesMask::LOCKED_REVOLUTE_AXES,
            limits_degrees.map(|limits| (JointAxis::AngX, limits.map(f32::to_radians))),
        ),
        JointKind::Slider { limits, .. } => (
            JointAxesMask::LOCKED_PRISMATIC_AXES,
            limits.map(|limits| (JointAxis::LinX, limits)),
        ),
        JointKind::Ball { .. } => return None,
    };
    let mut joint = GenericJointBuilder::new(locked)
        .local_frame1(frames[0])
        .local_frame2(frames[1])
        .contacts_enabled(false);
    if let Some((axis, limits)) = limits {
        let [start, end] = limits.map(|limit| limit * limit_unit);
        joint = joint.limits(axis, [start.min(end), start.max(end)]);
    }
    Some(joint.build())
}

/// A 2D joint has no drive, so its limits stay.
pub(crate) fn widened(kind: &JointKind, _relative: Rotation) -> JointKind {
    *kind
}
