//! A shape cast that stops at a margin before the surface that it hits.
//!
//! The target distance of parry can miss a surface that is much larger than the shape, and a
//! character then falls through its floor. This cast goes to the bare shapes and moves the time
//! back along the normal, as the first form of `CharacterVirtual` in Jolt Physics did (MIT):
//! <https://github.com/jrouwe/JoltPhysics/commit/5237d4a31>.

use super::dim::rapier::geometry::{ColliderHandle, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{
    DefaultQueryDispatcher, QueryDispatcher, ShapeCastStatus, Unsupported,
};
use super::dim::rapier::pipeline::QueryPipeline;
use super::near_part::{NearPartDispatcher, Way};

/// Two shapes that are nearer than this touch.
const TOUCH_DISTANCE: Real = 0.001;
/// The way from the start to the place that gives the normal of a touch.
const NORMAL_DISTANCE: Real = 0.005;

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
    // The bare shapes can meet after the end of the move, also on the next collider of a floor.
    let size = shape.compute_aabb(pose).extents().max_element();
    let further = ShapeCastOptions {
        max_time_of_impact: options.max_time_of_impact + size,
        ..options
    };
    QueryPipeline {
        dispatcher: &margin_dispatcher(options.max_time_of_impact),
        ..*queries
    }
    .cast_shape(pose, direction, shape, further)
}

/// The query pipeline selects the first collider from the times of its dispatcher, so the margin
/// must be in the time of each pair of shapes.
///
/// `max_time` is the end of the move. The time limit of the options is after it.
pub(super) fn margin_dispatcher(max_time: Real) -> impl QueryDispatcher {
    NearPartDispatcher {
        way: Way::Full,
        cast_pair: move |pos12: &Pose,
                         vel12: Vector,
                         g1: &dyn Shape,
                         g2: &dyn Shape,
                         options: ShapeCastOptions| {
            cast_pair(max_time, pos12, vel12, g1, g2, options)
        },
    }
}

/// The bare cast has no time limit, because the margin can move a later hit back into the move.
fn cast_pair(
    max_time: Real,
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
        let closing = -hit.normal1.dot(vel12);
        let time = (hit.time_of_impact - options.target_distance / closing).max(0.0);
        (closing > 0.0 && time <= max_time).then_some(ShapeCastHit {
            time_of_impact: time,
            ..hit
        })
    }))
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
