//! The push of a character out of the colliders that it overlaps at the start of a move. It is
//! `check_and_fix_penetrations` of the character controller of rapier2d and rapier3d 0.36.1
//! (https://github.com/dimforge/rapier), by Sébastien Crozet and the other authors of Rapier,
//! under the Apache-2.0 licence. ADR 0013 tells what changed and why.

use super::dim::rapier::geometry::{Collider, ColliderHandle, Shape};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::pipeline::QueryPipeline;
use super::margin_cast::cast_with_margin;
use super::near_part::overlap;

/// Gives the translation that moves `shape` out of each collider and restores the `margin`, by at
/// most a quarter of the height of the shape.
pub(super) fn push_out(
    queries: &QueryPipeline,
    shape: &dyn Shape,
    pose: &Pose,
    margin: Real,
) -> Vector {
    let max_length = shape.compute_local_aabb().extents().y * 0.25;
    let mut translation = Vector::ZERO;
    let mut length = 0.0;

    // Run a few passes so that getting pushed out of one collider doesn’t leave the
    // character stuck inside another one.
    for _ in 0..4 {
        let bounds = shape
            .compute_aabb(&(Pose::from_translation(translation) * *pose))
            .loosened(margin);
        let mut corrected = false;

        for (_, collider) in queries.intersect_aabb_conservative(bounds) {
            let pose = Pose::from_translation(translation) * *pose;
            let pos12 = collider.position().inv_mul(&pose);

            if let Some((normal, depth)) = overlap(&pos12, collider.shape(), shape) {
                let push = (margin + depth).min(max_length - length);
                if push <= 0.0 {
                    return translation;
                }

                // A collider that the character does not overlap stops the push. Else a push out
                // of a floor can go through a thin ceiling.
                let direction = collider.position().rotation * normal;
                let is_free = |_: ColliderHandle, other: &Collider| {
                    let pos12 = other.position().inv_mul(&pose);
                    overlap(&pos12, other.shape(), shape).is_none()
                };
                let mut others = *queries;
                others.filter.predicate = Some(&is_free);
                let push = cast_with_margin(
                    &others,
                    &pose,
                    direction,
                    shape,
                    ShapeCastOptions {
                        target_distance: margin,
                        stop_at_penetration: false,
                        max_time_of_impact: push,
                        compute_impact_geometry_on_penetration: true,
                    },
                )
                .map_or(push, |(_, hit)| hit.time_of_impact);

                translation += direction * push;
                length += push;
                corrected |= push > 0.0;
            }
        }

        if !corrected {
            break;
        }
    }
    translation
}
