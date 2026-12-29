//! The push of a character out of the colliders that it overlaps at the start of a move. The
//! passes and the longest push come from `check_and_fix_penetrations` in the character controller
//! of rapier2d and rapier3d 0.36.1 (https://github.com/dimforge/rapier), by Sébastien Crozet and
//! the other authors of Rapier, under the Apache-2.0 licence. ADR 0013 tells what changed and why.

use super::dim::rapier::geometry::{Collider, ColliderHandle, Shape};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::pipeline::QueryPipeline;
use super::dim::rapier::utils;
use super::margin_cast::cast_with_margin;
use super::near_part::overlap;

const PASSES: usize = 4;
/// The error of the push out of a V of two slopes of 80 degrees is 13% after this number. A later
/// pass corrects the rest.
const ITERATIONS: usize = 16;
const TOLERANCE: Real = 1.0e-4;

/// The push must go at least this distance along the normal.
#[derive(Clone, Copy)]
struct Limit {
    normal: Vector,
    distance: Real,
}

/// Gives the translation that moves `shape` out of each collider and restores the `margin`, by at
/// most a quarter of the height of the shape.
pub(super) fn push_out(
    queries: &QueryPipeline,
    shape: &dyn Shape,
    pose: &Pose,
    margin: Real,
) -> Vector {
    let mut length_left = shape.compute_local_aabb().extents().y * 0.25;
    let mut translation = Vector::ZERO;
    let mut stops: Vec<Limit> = Vec::new();

    for _ in 0..PASSES {
        let pose = Pose::from_translation(translation) * *pose;
        let bounds = shape.compute_aabb(&pose).loosened(margin);
        let (overlapped, mut limits): (Vec<ColliderHandle>, Vec<Limit>) = queries
            .intersect_aabb_conservative(bounds)
            .filter_map(|(handle, collider)| {
                let pos12 = collider.position().inv_mul(&pose);
                let (normal, depth) = overlap(&pos12, collider.shape(), shape)?;
                let limit = Limit {
                    normal: collider.position().rotation * normal,
                    distance: depth + margin,
                };
                Some((handle, limit))
            })
            .unzip();
        if overlapped.is_empty() {
            break;
        }
        limits.extend(&stops);
        let Some((direction, length)) =
            utils::try_normalize_and_get_length(push_in_limits(&limits), TOLERANCE)
        else {
            break;
        };
        let length = length.min(length_left);

        // A collider that the character does not overlap stops the push. Else a push out of a floor
        // can go through a thin ceiling.
        let can_touch = queries.filter.predicate;
        let is_free = |handle: ColliderHandle, collider: &Collider| {
            !overlapped.contains(&handle) && can_touch.is_none_or(|test| test(handle, collider))
        };
        let mut others = *queries;
        others.filter.predicate = Some(&is_free);
        let hit = cast_with_margin(
            &others,
            &pose,
            direction,
            shape,
            ShapeCastOptions {
                target_distance: margin,
                stop_at_penetration: false,
                max_time_of_impact: length,
                compute_impact_geometry_on_penetration: true,
            },
        );
        let travel = hit.map_or(length, |(_, hit)| hit.time_of_impact);
        translation += direction * travel;
        length_left -= travel;
        stops.extend(hit.map(|(_, hit)| Limit {
            normal: hit.normal1,
            distance: 0.0,
        }));
    }
    translation
}

/// Gives a push that satisfies each limit, or zero if two colliders push against each other.
fn push_in_limits(limits: &[Limit]) -> Vector {
    let mut push = Vector::ZERO;
    for _ in 0..ITERATIONS {
        for limit in limits {
            push += limit.normal * (limit.distance - push.dot(limit.normal)).max(0.0);
        }
    }
    let goes_in = |limit: &Limit| push.dot(limit.normal) < -TOLERANCE;
    if limits.iter().any(goes_in) {
        return Vector::ZERO;
    }
    push
}
