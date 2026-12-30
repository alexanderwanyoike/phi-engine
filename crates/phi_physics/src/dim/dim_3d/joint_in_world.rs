use phi_core::Vec3;
use phi_scene::{GlobalTransform3D, Joint, JointKind};

pub(crate) fn centre(body: GlobalTransform3D) -> Vec3 {
    Vec3::from(body.0.translation)
}

/// The anchor and the free axis in the world, for the debug view.
pub(crate) fn joint_in_world(
    joint: &Joint,
    own: GlobalTransform3D,
) -> Option<(Vec3, Option<Vec3>)> {
    let axis = match joint.kind {
        JointKind::Fixed => None,
        JointKind::Hinge { axis, .. }
        | JointKind::Ball { axis, .. }
        | JointKind::Slider { axis, .. } => own.0.transform_vector3(axis).try_normalize(),
    };
    Some((own.0.transform_point3(joint.anchor), axis))
}
