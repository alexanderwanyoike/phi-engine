//! The platform of a character. As in `move_and_slide` of Godot 4.5
//! (https://github.com/godotengine/godot, MIT), it is the kinematic body of the last floor, and it
//! carries the character apart from the move of the script.

use super::dim::rapier::dynamics::{RigidBody, RigidBodyHandle};
use super::dim::rapier::geometry::{Collider, ColliderHandle, ColliderSet, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::pipeline::QueryPipeline;
use super::dim::rapier::utils;
use super::margin_cast::cast_with_margin;

/// A wall and a floor at the same time need two slides.
const SLIDES: usize = 3;
const MIN_LENGTH: Real = 1.0e-5;

/// A platform can change to another body kind or to a sensor while a character stands on it.
pub(super) fn can_carry(platform: &RigidBody, colliders: &ColliderSet) -> bool {
    let is_solid = |handle: &ColliderHandle| !colliders[*handle].is_sensor();
    platform.is_kinematic() && platform.colliders().iter().any(is_solid)
}

/// The motion of `point` in one step, if the platform keeps its velocity. On a platform that
/// turns it is a part of a circle, so the character does not go outward.
pub(super) fn motion_at_point(platform: &RigidBody, point: Vector, dt: Real) -> Vector {
    let local_center = &platform.mass_properties().local_mprops.local_com;
    let next = platform
        .vels()
        .integrate(dt, platform.position(), local_center);
    next * (platform.position().inverse() * point) - point
}

/// Moves `shape` with its platform, and gives the translation. The other colliders stop the
/// character, and it slides along them.
pub(super) fn carry(
    queries: &QueryPipeline,
    platform: RigidBodyHandle,
    shape: &dyn Shape,
    pose: &Pose,
    motion: Vector,
    margin: Real,
    mut hit_other: impl FnMut(ColliderHandle, &ShapeCastHit),
) -> Vector {
    let can_touch = queries.filter.predicate;
    let is_other = |handle: ColliderHandle, collider: &Collider| {
        collider.parent() != Some(platform) && can_touch.is_none_or(|test| test(handle, collider))
    };
    let mut others = *queries;
    others.filter.predicate = Some(&is_other);
    let mut translation = Vector::ZERO;
    let mut remaining = motion;
    for _ in 0..SLIDES {
        let Some((direction, length)) = utils::try_normalize_and_get_length(remaining, MIN_LENGTH)
        else {
            break;
        };
        let Some((handle, hit)) = cast_with_margin(
            &others,
            &(Pose::from_translation(translation) * *pose),
            direction,
            shape,
            ShapeCastOptions {
                target_distance: margin,
                stop_at_penetration: false,
                max_time_of_impact: length,
                compute_impact_geometry_on_penetration: true,
            },
        ) else {
            translation += remaining;
            break;
        };
        let travel = direction * hit.time_of_impact;
        translation += travel;
        hit_other(handle, &hit);
        remaining -= travel;
        remaining -= hit.normal1 * remaining.dot(hit.normal1).min(0.0);
    }
    translation
}
