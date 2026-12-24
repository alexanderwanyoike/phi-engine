//! Shape casts that use only a part of a large box.

use super::dim::rapier::geometry::{ColliderHandle, Cuboid, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{
    ClosestPoints, Contact, DefaultQueryDispatcher, NonlinearRigidMotion, QueryDispatcher,
    ShapeDistance, ShapeIntersection, Unsupported,
};
use super::dim::rapier::pipeline::QueryPipeline;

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
        cast_pair: |pos12: &Pose,
                    vel12: Vector,
                    g1: &dyn Shape,
                    g2: &dyn Shape,
                    options: ShapeCastOptions| {
            DefaultQueryDispatcher.cast_shapes(pos12, vel12, g1, g2, options)
        },
    };
    QueryPipeline {
        dispatcher: &dispatcher,
        ..*queries
    }
    .cast_shape(pose, direction, shape, options)
}

/// Casts each pair of shapes with `cast_pair`. Of a box, `cast_pair` gets only the part near the
/// move.
pub(super) struct NearPartDispatcher<F> {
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
        let Some((part, center)) = near_part(cuboid, pos12, vel12, g2, options.max_time_of_impact)
        else {
            return Ok(None);
        };
        let mut from_part = *pos12;
        from_part.translation -= center;
        let hit = (self.cast_pair)(&from_part, vel12, &part, g2, options)?;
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
