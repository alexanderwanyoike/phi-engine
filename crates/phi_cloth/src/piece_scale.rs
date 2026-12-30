use phi_core::{Vec3, World};
use phi_scene::{invertible_parent_transform_3d, world_transform_3d, RigClothPiece};

use crate::rest_shape::RestShape;

/// A scale change of more than this part of the scale at the build restarts a piece.
const RESTART_SCALE_CHANGE: f32 = 0.01;

/// The world scale of the anchor of the piece. `None` if a script despawned it.
pub(crate) fn anchor_scale(world: &World, shape: &RestShape) -> Option<Vec3> {
    let anchor = world_transform_3d(world, shape.anchor)?;
    Some(anchor.0.to_scale_rotation_translation().0)
}

/// A piece can run only with a world transform that has an inverse at the anchor and at each
/// parent of a free bone, as a body needs a parent with an inverse.
pub(crate) fn has_inverse(world: &World, piece: &RigClothPiece, shape: &RestShape) -> bool {
    let anchor = world_transform_3d(world, shape.anchor)
        .is_some_and(|anchor| invertible(anchor.0.matrix3.determinant()));
    let mut parents = Vec::new();
    anchor
        && shape.free.iter().all(|free| {
            if parents.contains(&free.parent) {
                return true;
            }
            parents.push(free.parent);
            invertible_parent_transform_3d(world, piece.bones[free.index]).is_ok()
        })
}

fn invertible(determinant: f32) -> bool {
    determinant.is_finite() && determinant != 0.0
}

/// The rest lengths of a piece come from the scale at its build, so a larger change restarts it.
pub(crate) fn scale_changed(built: Vec3, now: Vec3) -> bool {
    (now / built - Vec3::ONE).abs().max_element() > RESTART_SCALE_CHANGE
}
