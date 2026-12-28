//! Shape casts and overlaps that use only a part of a large box.

use super::dim::rapier::geometry::{ColliderHandle, Cuboid, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::{Aabb, BoundingVolume};
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{
    ClosestPoints, Contact, DefaultQueryDispatcher, NonlinearRigidMotion, QueryDispatcher,
    ShapeCastStatus, ShapeDistance, ShapeIntersection, Unsupported,
};
use super::dim::rapier::pipeline::QueryPipeline;
use super::margin_cast::MIN_CLOSING;

const BOUNDS_TOLERANCE: Real = 0.001;
/// The limit of Rapier for an overlap that its character controller corrects.
const OVERLAP_TOLERANCE: Real = 1.0e-5;
/// The distance at which conservative advancement stops with a hit.
const ADVANCE_TOLERANCE: Real = 1.0e-5;
/// A contact with a face needs one step, and a contact with a round side converges fast.
const ADVANCE_STEPS: usize = 32;

/// The shape cast of parry, with the near part of each box. It is precise also if a box is much
/// larger than the shape.
pub(super) fn cast_shape(
    queries: &QueryPipeline,
    pose: &Pose,
    direction: Vector,
    shape: &dyn Shape,
    options: ShapeCastOptions,
) -> Option<(ColliderHandle, ShapeCastHit)> {
    let dispatcher = NearPartDispatcher {
        way: Way::ToBox,
        cast_pair: |pos12: &Pose,
                    vel12: Vector,
                    g1: &dyn Shape,
                    g2: &dyn Shape,
                    options: ShapeCastOptions| {
            let hit = DefaultQueryDispatcher.cast_shapes(pos12, vel12, g1, g2, options)?;
            if hit.is_none() && g1.as_cuboid().is_some() && g2.as_support_map().is_some() {
                return advance(pos12, vel12, g1, g2, options.max_time_of_impact);
            }
            Ok(hit)
        },
    };
    QueryPipeline {
        dispatcher: &dispatcher,
        ..*queries
    }
    .cast_shape(pose, direction, shape, options)
}

/// The cast of parry can stop with no hit when `g2` is very near a face of the part. The float error
/// of its simplex then turns its search direction, and the support point is a far corner of the
/// face that gives no progress, until the limit of 100 steps. Conservative advancement with the
/// contact query does not stop there: the distance of two convex shapes in a translation is a
/// convex function of the time, so a step of the distance over the speed of approach does not go
/// past the first contact, and a shape that does not approach does not touch later.
///
/// Each step stops a little before the contact, because the contact query of parry is not precise
/// at a distance of 0. Of a capsule, it uses the segment and subtracts the radius, because the
/// query is also not precise for a round side that nearly touches a face. The round side of a
/// cylinder keeps an error of about 1% of the distance, so its hit can be late by about 2e-4.
pub(super) fn advance(
    pos12: &Pose,
    vel12: Vector,
    g1: &dyn Shape,
    g2: &dyn Shape,
    max_time: Real,
) -> Result<Option<ShapeCastHit>, Unsupported> {
    let (core, radius): (&dyn Shape, Real) = match g2.as_capsule() {
        Some(capsule) => (&capsule.segment, capsule.radius),
        None => (g2, 0.0),
    };
    let mut time = 0.0;
    for _ in 0..ADVANCE_STEPS {
        let mut at = *pos12;
        at.translation += vel12 * time;
        let Some(contact) = DefaultQueryDispatcher.contact(&at, g1, core, Real::MAX)? else {
            return Ok(None);
        };
        let gap = contact.dist - radius;
        let approach = -contact.normal1.dot(vel12);
        if approach <= MIN_CLOSING {
            return Ok(None);
        }
        if gap <= ADVANCE_TOLERANCE {
            return Ok(Some(ShapeCastHit {
                time_of_impact: time,
                witness1: contact.point1,
                witness2: contact.point2 + contact.normal2 * radius,
                normal1: contact.normal1,
                normal2: contact.normal2,
                status: ShapeCastStatus::Converged,
                subshape1: 0,
                subshape2: 0,
            }));
        }
        time += (gap - ADVANCE_TOLERANCE * 0.5) / approach;
        if time > max_time {
            return Ok(None);
        }
    }
    Ok(None)
}

/// The normal of `g1` and the depth of `g2` in `g1`, if they overlap. The contact query of parry has
/// the same error with a large box as its cast, so a box gives only its part near `g2`.
pub(super) fn overlap(pos12: &Pose, g1: &dyn Shape, g2: &dyn Shape) -> Option<(Vector, Real)> {
    let contact = match g1.as_cuboid() {
        Some(cuboid) => {
            let (part, center) = near_part(cuboid, pos12, Vector::ZERO, g2, 0.0)?;
            let mut from_part = *pos12;
            from_part.translation -= center;
            DefaultQueryDispatcher.contact(&from_part, &part, g2, 0.0)
        }
        None => DefaultQueryDispatcher.contact(pos12, g1, g2, 0.0),
    };
    contact
        .ok()?
        .filter(|contact| contact.dist < -OVERLAP_TOLERANCE)
        .map(|contact| (contact.normal1, -contact.dist))
}

/// The way of the move that makes the near part of a box.
#[derive(Clone, Copy)]
pub(super) enum Way {
    /// A margin can move a contact after the end of the way back into the move.
    Full,
    /// Only the way on which the shape can touch the box, for a cast with no margin.
    ToBox,
}

/// Casts each pair of shapes with `cast_pair`. Of a box, `cast_pair` gets only the part near the
/// move.
pub(super) struct NearPartDispatcher<F> {
    pub(super) way: Way,
    pub(super) cast_pair: F,
}

impl<F> QueryDispatcher for NearPartDispatcher<F>
where
    F: Fn(
            &Pose,
            Vector,
            &dyn Shape,
            &dyn Shape,
            ShapeCastOptions,
        ) -> Result<Option<ShapeCastHit>, Unsupported>
        + Send
        + Sync,
{
    fn cast_shapes(
        &self,
        pos12: &Pose,
        vel12: Vector,
        g1: &dyn Shape,
        g2: &dyn Shape,
        options: ShapeCastOptions,
    ) -> Result<Option<ShapeCastHit>, Unsupported> {
        let Some(cuboid) = g1.as_cuboid() else {
            return (self.cast_pair)(pos12, vel12, g1, g2, options);
        };
        let max_time = options.max_time_of_impact;
        let way = match self.way {
            Way::Full => Some((0.0, max_time)),
            Way::ToBox => way_to_box(cuboid, pos12, vel12, g2, max_time),
        };
        let Some((start, end)) = way else {
            return Ok(None);
        };
        let mut from = *pos12;
        from.translation += vel12 * start;
        let Some((part, center)) = near_part(cuboid, &from, vel12, g2, end - start) else {
            return Ok(None);
        };
        from.translation -= center;
        let near = ShapeCastOptions {
            max_time_of_impact: max_time - start,
            ..options
        };
        let hit = (self.cast_pair)(&from, vel12, &part, g2, near)?;
        Ok(hit.map(|hit| ShapeCastHit {
            time_of_impact: start + hit.time_of_impact,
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

/// The start and the end of the way on which `g2` can touch `cuboid` for the first time. A shorter
/// way gives a smaller part, and a time with a smaller float error.
///
/// The way starts when the bounds of `g2` touch the box. It ends when they leave the box or when
/// they are fully in it, because `g2` has then touched the box.
///
/// The way is longer by the size of `g2` on each end. The bounds touch the box also at the distance
/// `BOUNDS_TOLERANCE`, because a small error of the distance is a long time in a move that is nearly
/// parallel to a side.
fn way_to_box(
    cuboid: &Cuboid,
    pos12: &Pose,
    vel12: Vector,
    g2: &dyn Shape,
    max_time: Real,
) -> Option<(Real, Real)> {
    let bounds = g2.compute_aabb(pos12);
    let size = bounds.extents().max_element();
    let reach = cuboid.half_extents + bounds.half_extents();
    let (first, last) = Aabb::from_half_extents(Vector::ZERO, reach)
        .loosened(BOUNDS_TOLERANCE)
        .clip_line_parameters(bounds.center(), vel12)?;
    let start = (first - size).max(0.0);
    let mut end = (last + size).min(max_time);
    let inside = cuboid.half_extents - bounds.half_extents();
    if inside.min_element() > 0.0 {
        let fully_in = Aabb::from_half_extents(Vector::ZERO, inside)
            .clip_line_parameters(bounds.center(), vel12);
        if let Some((first, _)) = fully_in {
            end = end.min(first.max(0.0) + size);
        }
    }
    (start <= end).then_some((start, end))
}

/// The part of `cuboid` that `g2` can reach, and the center of this part. The precision of parry
/// goes down with the size of the largest shape, so a cast to the full box can miss.
///
/// The cut makes faces that the box does not have. The part must thus go past the move by the size
/// of `g2` on each side. All of `g2` then stays on the inner side of each new face, and a cast hits
/// a face only from its outer side. A face of the box inside the part keeps its place.
///
/// If `g2` starts in the box, the hit has the normal of the nearest face. When the center of `g2`
/// is deeper than half its size, that can be a face of the cut, so the cast gets the full box.
fn near_part(
    cuboid: &Cuboid,
    pos12: &Pose,
    vel12: Vector,
    g2: &dyn Shape,
    max_time: Real,
) -> Option<(Cuboid, Vector)> {
    let start = g2.compute_aabb(pos12);
    let size = start.extents().max_element();
    let depth = (cuboid.half_extents - start.center().abs()).min_element();
    if depth > size * 0.5 {
        return Some((*cuboid, Vector::ZERO));
    }
    let end = start.translated(vel12 * max_time);
    let near = start.merged(&end).loosened(size);
    let mins = near.mins.max(-cuboid.half_extents);
    let maxs = near.maxs.min(cuboid.half_extents);
    mins.cmple(maxs)
        .all()
        .then(|| (Cuboid::new((maxs - mins) * 0.5), (mins + maxs) * 0.5))
}
