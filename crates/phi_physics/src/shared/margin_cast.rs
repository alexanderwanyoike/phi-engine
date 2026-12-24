//! A shape cast that stops at a margin before the surface that it hits.
//!
//! The target distance of parry can miss a surface that is much larger than the shape, and a
//! character then falls through its floor. This cast goes to the bare shapes and moves the time
//! back along the normal, as the first form of `CharacterVirtual` in Jolt Physics did (MIT):
//! <https://github.com/jrouwe/JoltPhysics/commit/5237d4a31>.

use super::dim::rapier::geometry::{ColliderHandle, Cuboid, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{
    ClosestPoints, Contact, DefaultQueryDispatcher, NonlinearRigidMotion, QueryDispatcher,
    ShapeCastStatus, ShapeDistance, ShapeIntersection, Unsupported,
};
use super::dim::rapier::pipeline::QueryPipeline;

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
        dispatcher: &MarginDispatcher {
            max_time: options.max_time_of_impact,
        },
        ..*queries
    }
    .cast_shape(pose, direction, shape, further)
}

/// The query pipeline selects the first collider from the times of its dispatcher, so the margin
/// must be in the time of each pair of shapes.
pub(super) struct MarginDispatcher {
    /// The end of the move. The time limit of the options is after it.
    pub(super) max_time: Real,
}

impl MarginDispatcher {
    /// The bare cast has no time limit, because the margin can move a later hit back into the move.
    fn cast_pair(
        &self,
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
            (closing > 0.0 && time <= self.max_time).then_some(ShapeCastHit {
                time_of_impact: time,
                ..hit
            })
        }))
    }
}

impl QueryDispatcher for MarginDispatcher {
    fn cast_shapes(
        &self,
        pos12: &Pose,
        vel12: Vector,
        g1: &dyn Shape,
        g2: &dyn Shape,
        options: ShapeCastOptions,
    ) -> Result<Option<ShapeCastHit>, Unsupported> {
        let Some(cuboid) = g1.as_cuboid() else {
            return self.cast_pair(pos12, vel12, g1, g2, options);
        };
        let Some((part, center)) = near_part(cuboid, pos12, vel12, g2, options.max_time_of_impact)
        else {
            return Ok(None);
        };
        let mut from_part = *pos12;
        from_part.translation -= center;
        let hit = self.cast_pair(&from_part, vel12, &part, g2, options)?;
        Ok(hit.map(|hit| ShapeCastHit {
            witness1: hit.witness1 + center,
            ..hit
        }))
    }

    fn intersection_test(
        &self,
        pos12: &Pose,
        g1: &dyn Shape,
        g2: &dyn Shape,
    ) -> Result<ShapeIntersection, Unsupported> {
        DefaultQueryDispatcher.intersection_test(pos12, g1, g2)
    }

    fn distance(
        &self,
        pos12: &Pose,
        g1: &dyn Shape,
        g2: &dyn Shape,
    ) -> Result<ShapeDistance, Unsupported> {
        DefaultQueryDispatcher.distance(pos12, g1, g2)
    }

    fn contact(
        &self,
        pos12: &Pose,
        g1: &dyn Shape,
        g2: &dyn Shape,
        prediction: Real,
    ) -> Result<Option<Contact>, Unsupported> {
        DefaultQueryDispatcher.contact(pos12, g1, g2, prediction)
    }

    fn closest_points(
        &self,
        pos12: &Pose,
        g1: &dyn Shape,
        g2: &dyn Shape,
        max_distance: Real,
    ) -> Result<ClosestPoints, Unsupported> {
        DefaultQueryDispatcher.closest_points(pos12, g1, g2, max_distance)
    }

    fn cast_shapes_nonlinear(
        &self,
        motion1: &NonlinearRigidMotion,
        g1: &dyn Shape,
        motion2: &NonlinearRigidMotion,
        g2: &dyn Shape,
        start_time: Real,
        end_time: Real,
        stop_at_penetration: bool,
    ) -> Result<Option<ShapeCastHit>, Unsupported> {
        DefaultQueryDispatcher.cast_shapes_nonlinear(
            motion1,
            g1,
            motion2,
            g2,
            start_time,
            end_time,
            stop_at_penetration,
        )
    }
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

/// The part of `cuboid` that `g2` can reach, and the center of this part. The precision of parry
/// goes down with the size of the largest shape, so a cast to the full box can miss.
///
/// The cut makes faces that the box does not have. The part must thus go past the move by the size
/// of `g2` on each side. All of `g2` then stays on the inner side of each new face, and a cast hits
/// a face only from its outer side. A face of the box inside the part keeps its place.
fn near_part(
    cuboid: &Cuboid,
    pos12: &Pose,
    vel12: Vector,
    g2: &dyn Shape,
    max_time: Real,
) -> Option<(Cuboid, Vector)> {
    let start = g2.compute_aabb(pos12);
    let size = start.extents().max_element();
    let end = start.translated(vel12 * max_time);
    let near = start.merged(&end).loosened(size);
    let mins = near.mins.max(-cuboid.half_extents);
    let maxs = near.maxs.min(cuboid.half_extents);
    mins.cmple(maxs)
        .all()
        .then(|| (Cuboid::new((maxs - mins) * 0.5), (mins + maxs) * 0.5))
}
