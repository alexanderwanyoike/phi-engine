use phi_core::Vec2;
use phi_scene::{GlobalTransform2D, Joint, JointKind};

pub(crate) fn centre(body: GlobalTransform2D) -> Vec2 {
    body.affine.translation
}

/// The anchor and the free axis in the world, for the debug view. `None` for a ball, because the
/// 2D physics does not make it. The axis of a hinge goes out of the picture.
pub(crate) fn joint_in_world(
    joint: &Joint,
    own: GlobalTransform2D,
) -> Option<(Vec2, Option<Vec2>)> {
    let axis = match joint.kind {
        JointKind::Fixed | JointKind::Hinge { .. } => None,
        JointKind::Slider { axis, .. } => own
            .affine
            .transform_vector2(axis.truncate())
            .try_normalize(),
        JointKind::Ball { .. } => return None,
    };
    Some((own.affine.transform_point2(joint.anchor.truncate()), axis))
}
