//! A shape cast that stops at a margin before the surface that it hits.
//!
//! The target distance of parry can miss a surface that is much larger than the shape, and a
//! character then falls through its floor. This cast goes to the bare shapes and moves the time
//! back along the normal, as the first form of `CharacterVirtual` in Jolt Physics did (MIT):
//! <https://github.com/jrouwe/JoltPhysics/commit/5237d4a31>.

use std::ops::Range;

use super::dim::rapier::geometry::{ColliderHandle, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{
    DefaultQueryDispatcher, QueryDispatcher, ShapeCastStatus, Unsupported,
};
use super::dim::rapier::pipeline::QueryPipeline;
use super::flat_face::exact_normals;
use super::near_part::{NearPartDispatcher, Way};

/// Two shapes that are nearer than this touch.
const TOUCH_DISTANCE: Real = 0.001;
/// The way from the start to the place that gives the normal of a touch.
pub(super) const NORMAL_DISTANCE: Real = 0.005;

/// The approach stops at this distance from the margin.
const APPROACH_TOLERANCE: Real = 1.0e-4;
const MAX_APPROACH_STEPS: usize = 8;

/// The rounding error of a move along a surface. A cast to a large shape has a wrong time in such a
/// move, and the character then stays at its place.
pub(super) const MIN_CLOSING: Real = 1.0e-6;

/// How a cast finds the place of the margin.
#[derive(Clone, Copy)]
pub(super) enum Stop {
    /// From the normal of the touch, as if each surface was a plane. On a round shape, this is too
    /// early in a shallow hit.
    FromTouch,
    /// Nearer to the margin, step by step. A move cannot use this at the seam of two floors. It
    /// stops at the margin from the edge of the next floor, and the gap to its surface is then too
    /// small (`a_character_walks_on_a_wide_floor_of_two_parts`).
    Exact,
}

/// Casts `shape` along the unit vector `direction`, and stops at the target distance of `options`
/// before the first collider. A start inside this distance gives the time 0 if the cast goes
/// nearer to the surface.
pub(super) fn cast_with_margin(
    queries: &QueryPipeline,
    pose: &Pose,
    direction: Vector,
    shape: &dyn Shape,
    options: ShapeCastOptions,
) -> Option<(ColliderHandle, ShapeCastHit)> {
    cast(queries, pose, direction, shape, options, Stop::FromTouch)
}

/// The same cast, which goes to the margin also in a shallow hit of a round shape.
pub(super) fn cast_to_margin(
    queries: &QueryPipeline,
    pose: &Pose,
    direction: Vector,
    shape: &dyn Shape,
    options: ShapeCastOptions,
) -> Option<(ColliderHandle, ShapeCastHit)> {
    cast(queries, pose, direction, shape, options, Stop::Exact)
}

fn cast(
    queries: &QueryPipeline,
    pose: &Pose,
    direction: Vector,
    shape: &dyn Shape,
    options: ShapeCastOptions,
    stop: Stop,
) -> Option<(ColliderHandle, ShapeCastHit)> {
    // The bare shapes can meet after the end of the move, also on the next collider of a floor.
    let size = shape.compute_aabb(pose).extents().max_element();
    let further = ShapeCastOptions {
        max_time_of_impact: options.max_time_of_impact + size,
        ..options
    };
    QueryPipeline {
        dispatcher: &margin_dispatcher(options.max_time_of_impact, stop),
        ..*queries
    }
    .cast_shape(pose, direction, shape, further)
}

/// The query pipeline selects the first collider from the times of its dispatcher, so the margin
/// must be in the time of each pair of shapes.
///
/// `max_time` is the end of the move. The time limit of the options is after it.
pub(super) fn margin_dispatcher(max_time: Real, stop: Stop) -> impl QueryDispatcher {
    NearPartDispatcher {
        way: Way::Full,
        cast_pair: move |pos12: &Pose,
                         vel12: Vector,
                         g1: &dyn Shape,
                         g2: &dyn Shape,
                         options: ShapeCastOptions| {
            cast_pair(max_time, stop, pos12, vel12, g1, g2, options)
        },
    }
}

/// The bare cast has no time limit, because the margin can move a later hit back into the move.
fn cast_pair(
    max_time: Real,
    stop: Stop,
    pos12: &Pose,
    vel12: Vector,
    g1: &dyn Shape,
    g2: &dyn Shape,
    options: ShapeCastOptions,
) -> Result<Option<ShapeCastHit>, Unsupported> {
    let bare = ShapeCastOptions {
        target_distance: 0.0,
        max_time_of_impact: Real::MAX,
        ..options
    };
    let hit = match touch(pos12, vel12, g1, g2)? {
        Some(touch) => Some(touch),
        None => DefaultQueryDispatcher.cast_shapes(pos12, vel12, g1, g2, bare)?,
    };
    Ok(hit.and_then(|hit| {
        let (normal1, normal2) = exact_normals(pos12, g1, g2, hit.normal1, hit.normal2);
        let closing = -normal1.dot(vel12);
        let early = (hit.time_of_impact - options.target_distance / closing).max(0.0);
        let time = match stop {
            Stop::Exact if closing > MIN_CLOSING => {
                let distance = |time: Real| distance_at(pos12, vel12, g1, g2, time);
                // The time of parry can be too early, and parry can hit an edge that the shape
                // passes at a small distance.
                let touch = approach(vel12, 0.0, hit.time_of_impact..Real::MAX, distance);
                if distance(touch).is_some_and(|(gap, _)| gap > TOUCH_DISTANCE) {
                    return None;
                }
                let way = early..touch;
                approach(vel12, options.target_distance, way, distance)
            }
            _ => early,
        };
        (closing > MIN_CLOSING && time <= max_time).then_some(ShapeCastHit {
            time_of_impact: time,
            normal1,
            normal2,
            ..hit
        })
    }))
}

/// The distance of the shapes after `time`, and the normal of `g1`.
fn distance_at(
    pos12: &Pose,
    vel12: Vector,
    g1: &dyn Shape,
    g2: &dyn Shape,
    time: Real,
) -> Option<(Real, Vector)> {
    let mut at = *pos12;
    at.translation += vel12 * time;
    let contact = DefaultQueryDispatcher.contact(&at, g1, g2, Real::MAX);
    contact.ok()?.map(|contact| (contact.dist, contact.normal1))
}

/// The time in `way` at which the shapes are at the margin. The normal of a round shape turns
/// during the approach, so each step uses the normal at its place. The distance to a convex shape
/// falls most quickly at the start, so no step goes past the margin.
fn approach(
    vel12: Vector,
    margin: Real,
    way: Range<Real>,
    distance: impl Fn(Real) -> Option<(Real, Vector)>,
) -> Real {
    let mut time = way.start;
    for _ in 0..MAX_APPROACH_STEPS {
        let Some((distance, normal)) = distance(time) else {
            break;
        };
        let gap = distance - margin;
        let closing = -normal.dot(vel12);
        if gap < APPROACH_TOLERANCE || closing <= MIN_CLOSING {
            break;
        }
        time = (time + gap / closing).min(way.end);
    }
    time
}

/// The hit of two shapes that touch at the start.
///
/// The cast of parry can miss them, and its contact query gives a wrong normal at a gap of 0. The
/// normal thus comes from a place a little before the start, or after it if the shapes overlap.
fn touch(
    pos12: &Pose,
    vel12: Vector,
    g1: &dyn Shape,
    g2: &dyn Shape,
) -> Result<Option<ShapeCastHit>, Unsupported> {
    let Some(start) = DefaultQueryDispatcher.contact(pos12, g1, g2, TOUCH_DISTANCE)? else {
        return Ok(None);
    };
    if start.dist < -TOUCH_DISTANCE {
        return Ok(None);
    }
    let mut apart = *pos12;
    apart.translation -= vel12 * NORMAL_DISTANCE.copysign(start.dist);
    let contact = DefaultQueryDispatcher.contact(&apart, g1, g2, Real::MAX)?;
    Ok(contact.map(|contact| ShapeCastHit {
        time_of_impact: 0.0,
        witness1: contact.point1,
        witness2: contact.point2,
        normal1: contact.normal1,
        normal2: contact.normal2,
        status: ShapeCastStatus::PenetratingOrWithinTargetDist,
        subshape1: contact.subshape1,
        subshape2: contact.subshape2,
    }))
}
