//! The exact normal of a hit on a flat face.

use super::dim::nearest_face;
use super::dim::rapier::geometry::Shape;
use super::dim::rapier::math::{Pose, Real, Vector};

/// The largest difference between a normal of parry and the face that it belongs to. Parry gets
/// the normal from two points across the gap, so its error is the float error divided by the gap.
/// At 0.001, the smallest gap of a cast that does not start in a touch, this is enough for shapes
/// of up to 10 units. At the margin of 0.01, the error is 10 times smaller.
const MAX_TILT: Real = 0.005;

/// Gives `normal1` and `normal2` with the direction of the flat face that the shapes touch, if a
/// face is nearly in this direction.
pub(super) fn exact_normals(
    pos12: &Pose,
    g1: &dyn Shape,
    g2: &dyn Shape,
    normal1: Vector,
    normal2: Vector,
) -> (Vector, Vector) {
    if let Some(face) = exact_face(g1, normal1) {
        (face, pos12.rotation.inverse() * -face)
    } else if let Some(face) = exact_face(g2, normal2) {
        (pos12.rotation * -face, face)
    } else {
        (normal1, normal2)
    }
}

fn exact_face(shape: &dyn Shape, normal: Vector) -> Option<Vector> {
    nearest_face(shape, normal).filter(|face| (*face - normal).length() < MAX_TILT)
}
