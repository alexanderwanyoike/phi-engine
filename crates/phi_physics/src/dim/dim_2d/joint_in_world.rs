use phi_core::Vec2;
use phi_scene::{GlobalTransform2D, Joint};

pub(crate) fn centre(body: GlobalTransform2D) -> Vec2 {
    body.affine.translation
}

/// The debug view draws no 2D joints yet.
pub(crate) fn joint_in_world(_: &Joint, _: GlobalTransform2D) -> Option<(Vec2, Option<Vec2>)> {
    None
}
