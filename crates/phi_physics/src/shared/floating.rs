//! The move of a floating character. It follows `CharacterBody2D::_move_and_slide_floating` and
//! `CharacterBody3D::_move_and_slide_floating` of Godot 4.4 (https://github.com/godotengine/godot),
//! by Juan Linietsky, Ariel Manzur and the Godot contributors, under the MIT licence.

use super::dim::rapier::geometry::{ColliderHandle, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::pipeline::QueryPipeline;
use super::dim::rapier::utils;
use super::dim::FLOATING_SLIDES;
use super::margin_cast::cast_with_margin;

/// The shape moves this far along the normal of each hit, so that the next cast starts outside
/// the surface. Rapier's controller adds the same nudge to the motion that is left, but here no
/// cast checks it.
const NORMAL_NUDGE: Real = 1.0e-4;
/// Godot gives `wall_min_slide_angle` 15 degrees and adds `FLOOR_ANGLE_THRESHOLD` to it.
const MIN_SLIDE_ANGLE: Real = 15.0 * std::f32::consts::PI / 180.0 + 0.01;
/// `is_zero_approx` and `CMP_EPSILON` of Godot.
const ZERO_LENGTH: Real = 1.0e-5;

/// Moves `shape` from `pose` along `motion`, and gives the translation. Each hit is a wall.
pub(super) fn move_floating(
    queries: &QueryPipeline,
    shape: &dyn Shape,
    pose: &Pose,
    motion: Vector,
    margin: Real,
    mut hit_wall: impl FnMut(ColliderHandle, &ShapeCastHit),
) -> Vector {
    let Some((forward, _)) = utils::try_normalize_and_get_length(motion, ZERO_LENGTH) else {
        return Vector::ZERO;
    };
    // The bits of the cosine must be the same on each target.
    let straight_on = libm::cosf(MIN_SLIDE_ANGLE);
    let mut translation = Vector::ZERO;
    let mut remaining = motion;
    for slide in 0..FLOATING_SLIDES {
        let Some((direction, length)) = utils::try_normalize_and_get_length(remaining, ZERO_LENGTH)
        else {
            break;
        };
        let start = translation;
        let Some((handle, hit)) = cast_with_margin(
            queries,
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
        translation += travel + hit.normal1 * NORMAL_NUDGE;
        hit_wall(handle, &hit);
        let rest = remaining - travel;
        if rest.length() <= ZERO_LENGTH {
            break;
        }
        if hit.normal1.dot(-forward) > straight_on {
            if hit.time_of_impact < margin + ZERO_LENGTH {
                translation = start;
            }
            break;
        }
        let along_wall = rest - hit.normal1 * rest.dot(hit.normal1);
        remaining = if slide == 0 {
            along_wall.normalize_or_zero() * (length - hit.time_of_impact)
        } else {
            along_wall
        };
        if remaining.dot(motion) <= 0.0 {
            break;
        }
    }
    translation
}
