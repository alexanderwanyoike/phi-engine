//! The contacts of a character with a collider near it, from which it finds its ground.

use super::dim::rapier::geometry::{Collider, ContactManifold, Shape};
use super::dim::rapier::math::{Pose, Real};
use super::dim::rapier::parry::query::{
    DefaultQueryDispatcher, PersistentQueryDispatcher, Unsupported,
};
use super::margin_cast::NORMAL_DISTANCE;

/// Parry gives a normal with no meaning, or no contact, if the cores of two shapes are nearer than
/// about 2e-6.
const CORE_TOUCH: Real = 1.0e-5;
/// The normal of a floor that the character touches comes from this height above its place. The
/// margin of Godot (MIT) also keeps its query away from a distance of 0.
const LIFT: Real = NORMAL_DISTANCE;

/// The contacts of `shape` at `pose`, as the first shape, with `collider`.
///
/// A higher place is further from each floor, so the second query never finds a floor that is
/// further away than `prediction`.
pub(super) fn ground_contacts(
    shape: &dyn Shape,
    pose: &Pose,
    collider: &Collider,
    prediction: Real,
) -> Result<Vec<ContactManifold>, Unsupported> {
    let contacts_at = |pose: &Pose| {
        let mut manifolds = Vec::new();
        DefaultQueryDispatcher
            .contact_manifolds(
                &pose.inv_mul(collider.position()),
                shape,
                collider.shape(),
                prediction,
                &mut manifolds,
                &mut None,
            )
            .map(|()| manifolds)
    };
    let manifolds = contacts_at(pose)?;
    // Two boxes have a correct normal at each distance, and a lift can turn a wall into a floor.
    if shape.as_cuboid().is_some() && collider.shape().as_cuboid().is_some() {
        return Ok(manifolds);
    }
    let radius = core_radius(shape) + core_radius(collider.shape());
    let mut points = manifolds
        .iter()
        .flat_map(|manifold| &manifold.points)
        .peekable();
    if points.peek().is_some() && points.all(|point| (point.dist + radius).abs() > CORE_TOUCH) {
        return Ok(manifolds);
    }

    let mut lifted = *pose;
    lifted.translation.y += LIFT;
    let mut manifolds = contacts_at(&lifted)?;
    for manifold in &mut manifolds {
        let closer = LIFT * (pose.rotation * manifold.local_n1).y;
        for point in &mut manifold.points {
            point.dist += closer;
        }
    }
    Ok(manifolds)
}

/// Parry calculates the distance of the cores, and then subtracts this radius.
fn core_radius(shape: &dyn Shape) -> Real {
    let ball = shape.as_ball().map(|ball| ball.radius);
    let round = || Some(shape.as_polygonal_feature_map()?.1);
    ball.or_else(round).unwrap_or(0.0)
}
