// This file is a copy of `src/control/character_controller.rs` of rapier2d and rapier3d 0.36.1
// (https://github.com/dimforge/rapier), by Sébastien Crozet <sebcrozet@dimforge.com> and the
// other authors of Rapier. The two crates have the same file. Rapier has the Apache-2.0 licence,
// and its full text is in `LICENSE-APACHE` at the root of this repository.
//
// Phi changed this file. ADR 0013 and THIRD_PARTY.md tell what changed and why. The functions
// keep the order of the original, so that a comparison with a new Rapier release is simple.

use super::dim::rapier::control::{CharacterCollision, EffectiveCharacterMovement};
use super::dim::rapier::geometry::{ColliderHandle, ContactManifold, Shape, ShapeCastHit};
use super::dim::rapier::math::{Pose, Real, Vector};
use super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::dim::rapier::parry::query::details::ShapeCastOptions;
use super::dim::rapier::parry::query::{DefaultQueryDispatcher, PersistentQueryDispatcher};
use super::dim::rapier::pipeline::{QueryFilterFlags, QueryPipeline};
use super::dim::rapier::utils;
use super::dim::{angle_with_no_sign, horizontal_tangent_dir};
use super::margin_cast::{cast_to_margin, cast_with_margin};
use super::push_out::push_out;

/// The floor on which a character stands after a step.
pub(super) struct StepFloor {
    pub(super) collider: ColliderHandle,
    pub(super) normal: Vector,
}

/// A smaller height is a float error, and not a part of a step.
const MIN_STEP_HEIGHT: Real = 1.0e-4;

#[derive(Copy, Clone, Debug, PartialEq)]
/// A length measure used for various options of a character controller.
pub enum CharacterLength {
    /// The length is specified as an absolute value, independent from the character shape’s size.
    Absolute(Real),
}

impl CharacterLength {
    fn get(self) -> Real {
        match self {
            Self::Absolute(x) => x,
        }
    }
}

#[derive(Debug)]
struct HitInfo {
    toi: ShapeCastHit,
    is_wall: bool,
    is_nonslip_slope: bool,
}

/// Configuration for the auto-stepping character controller feature.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CharacterAutostep {
    /// The maximum step height a character can automatically step over.
    pub max_height: CharacterLength,
    /// The minimum width of free space that must be available after stepping on a stair.
    pub min_width: CharacterLength,
    /// Can the character automatically step over dynamic bodies too?
    pub include_dynamic_bodies: bool,
}

#[derive(Debug)]
struct HitDecomposition {
    normal_part: Vector,
    horizontal_tangent: Vector,
    vertical_tangent: Vector,
    // NOTE: we don’t store the penetration part since we don’t really need it
    //       for anything.
}

impl HitDecomposition {
    pub fn unconstrained_slide_part(&self) -> Vector {
        self.normal_part + self.horizontal_tangent + self.vertical_tangent
    }
}

/// A kinematic character controller for player/NPC movement (walking, climbing, sliding).
///
/// This provides classic game character movement: walking on floors, sliding on slopes,
/// climbing stairs, and snapping to ground. It's kinematic (not physics-based), meaning
/// you control movement directly rather than applying forces.
///
/// **Not suitable for:** Ragdolls, vehicles, or physics-driven movement (use dynamic bodies instead).
///
/// # How it works
///
/// 1. You provide desired movement (e.g., "move forward 5 units")
/// 2. Controller casts the character shape through the world
/// 3. It handles collisions: sliding along walls, stepping up stairs, snapping to ground
/// 4. Returns the final movement to apply
#[derive(Copy, Clone, Debug)]
pub struct KinematicCharacterController {
    /// The direction that goes "up". Used to determine where the floor is, and the floor’s angle.
    pub up: Vector,
    /// A small gap to preserve between the character and its surroundings.
    ///
    /// This value should not be too large to avoid visual artifacts, but shouldn’t be too small
    /// (must not be zero) to improve numerical stability of the character controller.
    pub offset: CharacterLength,
    /// Should the character try to slide against the floor if it hits it?
    pub slide: bool,
    /// Should the character automatically step over small obstacles? (disabled by default)
    ///
    /// Note that autostepping is currently a very computationally expensive feature, so it
    /// is disabled by default.
    pub autostep: Option<CharacterAutostep>,
    /// The maximum angle (radians) between the floor’s normal and the `up` vector that the
    /// character is able to climb.
    pub max_slope_climb_angle: Real,
    /// The minimum angle (radians) between the floor’s normal and the `up` vector before the
    /// character starts to slide down automatically.
    pub min_slope_slide_angle: Real,
    /// Should the character be automatically snapped to the ground if the distance between
    /// the ground and its feed are smaller than the specified threshold?
    pub snap_to_ground: Option<CharacterLength>,
    /// Increase this number if your character appears to get stuck when sliding against surfaces.
    ///
    /// This is a small distance applied to the movement toward the contact normals of shapes hit
    /// by the character controller. This helps shape-casting not getting stuck in an always-penetrating
    /// state during the sliding calculation.
    ///
    /// This value should remain fairly small since it can introduce artificial "bumps" when sliding
    /// along a flat surface.
    pub normal_nudge_factor: Real,
}

impl Default for KinematicCharacterController {
    fn default() -> Self {
        Self {
            up: Vector::Y,
            offset: CharacterLength::Absolute(0.01),
            slide: true,
            autostep: None,
            max_slope_climb_angle: std::f32::consts::FRAC_PI_4,
            min_slope_slide_angle: std::f32::consts::FRAC_PI_4,
            snap_to_ground: Some(CharacterLength::Absolute(0.2)),
            normal_nudge_factor: 1.0e-4,
        }
    }
}

impl KinematicCharacterController {
    /// Computes the possible movement for a shape.
    pub fn move_shape(
        &self,
        queries: &QueryPipeline,
        character_shape: &dyn Shape,
        character_pos: &Pose,
        desired_translation: Vector,
        was_on_platform: bool,
        mut events: impl FnMut(CharacterCollision, Option<StepFloor>),
    ) -> EffectiveCharacterMovement {
        let mut result = EffectiveCharacterMovement {
            translation: Vector::ZERO,
            grounded: false,
            is_sliding_down_slope: false,
        };

        // 1. Depenetrate, also when there is a desired movement, as in Godot (MIT). The shape-casting
        //    loop below never runs without one, so obstacles pushed into the character would tunnel
        //    through it (#485). The loop does not move the character out of a collider.
        let push = push_out(queries, character_shape, character_pos, self.offset.get());

        result.translation = push;
        let mut translation_remaining = desired_translation;

        let grounded_at_starting_pos = self.detect_grounded_status(
            queries,
            character_shape,
            &(Pose::from_translation(result.translation) * *character_pos),
        );

        let mut max_iters = 20;
        let offset = self.offset.get();
        let mut is_moving = false;

        while let Some((translation_dir, translation_dist)) =
            utils::try_normalize_and_get_length(translation_remaining, 1.0e-5)
        {
            if max_iters == 0 {
                break;
            } else {
                max_iters -= 1;
            }
            is_moving = true;

            // 2. Cast towards the movement direction.
            if let Some((handle, hit)) = cast_with_margin(
                queries,
                &(Pose::from_translation(result.translation) * *character_pos),
                translation_dir,
                character_shape,
                ShapeCastOptions {
                    target_distance: offset,
                    stop_at_penetration: false,
                    max_time_of_impact: translation_dist,
                    compute_impact_geometry_on_penetration: true,
                },
            ) {
                // We hit something, compute and apply the allowed interference-free translation.
                let allowed_dist = hit.time_of_impact;
                let allowed_translation = translation_dir * allowed_dist;
                result.translation += allowed_translation;
                translation_remaining -= allowed_translation;

                let collision = CharacterCollision {
                    handle,
                    character_pos: Pose::from_translation(result.translation) * *character_pos,
                    translation_applied: result.translation,
                    translation_remaining,
                    hit,
                };

                let hit_info = self.compute_hit_info(hit);

                // Try to go upstairs. As in Jolt Physics (MIT), only a walk into the surface can be a
                // step. Else the fall of a character that slides along a wall lifts it.
                let [_, walk] = self.split_into_components(desired_translation);
                let step_floor = if walk.dot(hit_info.toi.normal1) < 0.0 {
                    self.handle_stairs(
                        *queries,
                        character_shape,
                        &(Pose::from_translation(result.translation) * *character_pos),
                        handle,
                        &hit_info,
                        desired_translation,
                        &mut translation_remaining,
                        &mut result,
                    )
                } else {
                    None
                };
                let is_step = step_floor.is_some();
                events(collision, step_floor);
                if !is_step {
                    // No stairs, try to move along slopes.
                    translation_remaining = self.handle_slopes(
                        &hit_info,
                        desired_translation,
                        translation_remaining,
                        self.normal_nudge_factor,
                        &mut result,
                    );
                }
            } else {
                // No interference along the path.
                result.translation += translation_remaining;
                result.grounded = self.detect_grounded_status(
                    queries,
                    character_shape,
                    &(Pose::from_translation(result.translation) * *character_pos),
                );
                break;
            }
            result.grounded = self.detect_grounded_status(
                queries,
                character_shape,
                &(Pose::from_translation(result.translation) * *character_pos),
            );

            if !self.slide {
                break;
            }
        }
        // When not moving, `detect_grounded_status` is not reached
        // so we call it explicitly here.
        if !is_moving {
            result.grounded = self.detect_grounded_status(
                queries,
                character_shape,
                &(Pose::from_translation(result.translation) * *character_pos),
            );
        }
        // If needed, and if we are not already grounded, snap to the ground. As in Godot (MIT), a
        // character on a platform was on the floor before. A platform that turns back can be
        // further away than the ground prediction.
        if grounded_at_starting_pos || was_on_platform {
            self.snap_to_ground(
                queries,
                character_shape,
                &(Pose::from_translation(result.translation) * *character_pos),
                push,
                &mut result,
            );
        }

        // Return the result.
        result
    }

    fn snap_to_ground(
        &self,
        queries: &QueryPipeline,
        character_shape: &dyn Shape,
        character_pos: &Pose,
        push: Vector,
        result: &mut EffectiveCharacterMovement,
    ) -> Option<(ColliderHandle, ShapeCastHit)> {
        if let Some(snap_distance) = self.snap_to_ground {
            // The push out of a floor is not a move up.
            if (result.translation - push).dot(self.up) <= 0.0 {
                let snap_distance = snap_distance.get();
                let offset = self.offset.get();
                if let Some((hit_handle, hit)) = cast_with_margin(
                    queries,
                    character_pos,
                    -self.up,
                    character_shape,
                    ShapeCastOptions {
                        target_distance: offset,
                        stop_at_penetration: false,
                        max_time_of_impact: snap_distance,
                        compute_impact_geometry_on_penetration: true,
                    },
                ) {
                    // Apply the snap.
                    result.translation -= self.up * hit.time_of_impact;
                    result.grounded = true;
                    return Some((hit_handle, hit));
                }
            }
        }

        None
    }

    fn predict_ground(&self) -> Real {
        self.offset.get() + 0.05
    }

    fn detect_grounded_status(
        &self,
        queries: &QueryPipeline,
        character_shape: &dyn Shape,
        character_pos: &Pose,
    ) -> bool {
        let prediction = self.predict_ground();

        // TODO: allow custom dispatchers.
        let dispatcher = DefaultQueryDispatcher;

        let mut manifolds: Vec<ContactManifold> = vec![];
        let character_aabb = character_shape
            .compute_aabb(character_pos)
            .loosened(prediction);

        for (_, collider) in queries.intersect_aabb_conservative(character_aabb) {
            manifolds.clear();
            let pos12 = character_pos.inv_mul(collider.position());
            let _ = dispatcher.contact_manifolds(
                &pos12,
                character_shape,
                collider.shape(),
                prediction,
                &mut manifolds,
                &mut None,
            );

            for m in &manifolds {
                if self.is_grounded_at_contact_manifold(m, character_pos) {
                    return true;
                }
            }
        }
        false
    }

    fn is_grounded_at_contact_manifold(
        &self,
        manifold: &ContactManifold,
        character_pos: &Pose,
    ) -> bool {
        let normal = -(character_pos.rotation * manifold.local_n1);

        // For the controller to be grounded, the angle between the contact normal and the up vector
        // has to be smaller than acos(1.0e-3) = 89.94 degrees.
        if normal.dot(self.up) >= 1.0e-3 {
            let prediction = self.predict_ground();
            for contact in &manifold.points {
                if contact.dist <= prediction {
                    return true;
                }
            }
        }
        false
    }

    fn handle_slopes(
        &self,
        hit: &HitInfo,
        movement_input: Vector,
        translation_remaining: Vector,
        normal_nudge_factor: Real,
        result: &mut EffectiveCharacterMovement,
    ) -> Vector {
        let [_vertical_input, horizontal_input] = self.split_into_components(movement_input);
        let decomp = self.decompose_hit(translation_remaining, &hit.toi);
        let normal = hit.toi.normal1;
        let remaining_climb = self.climb_along_surface(translation_remaining, normal);

        // An object is trying to slip if the tangential movement induced by its vertical movement
        // points downward.
        let slipping_intent = self.climb_along_surface(horizontal_input, normal) < 0.0;
        // An object is slipping if its vertical movement points downward.
        let slipping = remaining_climb < 0.0;

        // An object is trying to climb if its vertical input motion points upward.
        let climbing_intent = self.up.dot(_vertical_input) > 0.0;
        // An object is climbing if the tangential movement induced by its vertical movement points upward.
        let climbing = remaining_climb > 0.0;

        let allowed_movement = if hit.is_wall && climbing && !climbing_intent {
            // Can’t climb the slope, remove the vertical tangent motion induced by the forward motion.
            decomp.horizontal_tangent + decomp.normal_part
        } else if hit.is_nonslip_slope && slipping && !slipping_intent {
            // Prevent the vertical movement from sliding down.
            decomp.horizontal_tangent + decomp.normal_part
        } else {
            // Let it slide (including climbing the slope).
            result.is_sliding_down_slope = true;
            decomp.unconstrained_slide_part()
        };

        allowed_movement + normal * normal_nudge_factor
    }

    /// The height that a slide of `translation` along the surface gives, negative for a slide down.
    ///
    /// Rapier takes this from `decompose_hit`, which subtracts the normal part. But the shape cast
    /// can give a flat floor the normal (0, 0.99999994), and then a float error of about -1e-9
    /// stays. The controller took it for a slip, and the whole step of a walk went away. The form
    /// here is the same value for a unit normal, and it is exactly zero for a flat floor.
    fn climb_along_surface(&self, translation: Vector, normal: Vector) -> Real {
        let [vertical, horizontal] = self.split_into_components(translation);
        let [vertical_normal, horizontal_normal] = self.split_into_components(normal);
        self.up.dot(vertical) * horizontal_normal.length_squared()
            - horizontal.dot(horizontal_normal) * self.up.dot(vertical_normal)
    }

    fn split_into_components(&self, translation: Vector) -> [Vector; 2] {
        let vertical_translation = self.up * (self.up.dot(translation));
        let horizontal_translation = translation - vertical_translation;
        [vertical_translation, horizontal_translation]
    }

    fn compute_hit_info(&self, toi: ShapeCastHit) -> HitInfo {
        let angle_with_floor = angle_with_no_sign(self.up, toi.normal1);
        // A float error can turn the normal of a wall down, so a ceiling needs the same angle from
        // straight down as in `move_and_slide`.
        let is_ceiling = angle_with_no_sign(-self.up, toi.normal1) <= self.max_slope_climb_angle;
        let is_wall = angle_with_floor >= self.max_slope_climb_angle && !is_ceiling;
        let is_nonslip_slope = angle_with_floor <= self.min_slope_slide_angle;

        HitInfo {
            toi,
            is_wall,
            is_nonslip_slope,
        }
    }

    fn decompose_hit(&self, translation: Vector, hit: &ShapeCastHit) -> HitDecomposition {
        let dist_to_surface = translation.dot(hit.normal1);
        let normal_part;
        let penetration_part;

        if dist_to_surface < 0.0 {
            normal_part = Vector::ZERO;
            penetration_part = dist_to_surface * hit.normal1;
        } else {
            penetration_part = Vector::ZERO;
            normal_part = dist_to_surface * hit.normal1;
        }

        let tangent = translation - normal_part - penetration_part;
        let horizontal_tangent_dir = horizontal_tangent_dir(hit.normal1, self.up);

        let horizontal_tangent_dir = horizontal_tangent_dir.try_normalize().unwrap_or_default();
        let horizontal_tangent = tangent.dot(horizontal_tangent_dir) * horizontal_tangent_dir;
        let vertical_tangent = tangent - horizontal_tangent;

        HitDecomposition {
            normal_part,
            horizontal_tangent,
            vertical_tangent,
        }
    }

    // Rapier allows this lint for its crate. The copy keeps the other arguments of the original.
    #[allow(clippy::too_many_arguments)]
    fn handle_stairs(
        &self,
        mut queries: QueryPipeline,
        character_shape: &dyn Shape,
        character_pos: &Pose,
        stair_handle: ColliderHandle,
        hit: &HitInfo,
        movement_input: Vector,
        translation_remaining: &mut Vector,
        result: &mut EffectiveCharacterMovement,
    ) -> Option<StepFloor> {
        let autostep = self.autostep?;

        // Only try to autostep on walls.
        if !hit.is_wall {
            return None;
        }

        let offset = self.offset.get();
        let min_width = autostep.min_width.get() + offset;
        let max_height = autostep.max_height.get() + offset;

        if !autostep.include_dynamic_bodies {
            if queries
                .colliders
                .get(stair_handle)
                .and_then(|co| co.parent())
                .and_then(|handle| queries.bodies.get(handle))
                .map(|b| b.is_dynamic())
                == Some(true)
            {
                // The "stair" is a dynamic body, which the user wants to ignore.
                return None;
            }

            queries.filter.flags |= QueryFilterFlags::EXCLUDE_DYNAMIC;
        }

        let shifted_character_pos = Pose::from_parts(
            character_pos.translation + self.up * max_height,
            character_pos.rotation,
        );

        let [_, walk] = self.split_into_components(*translation_remaining);
        let direction = walk.try_normalize()?;
        let [_, normal] = self.split_into_components(hit.toi.normal1);
        let into_step = -normal.try_normalize()?;
        // A jump gets no help at a step.
        let goes_up = movement_input.dot(self.up) > 0.0;

        if cast_with_margin(
            &queries,
            character_pos,
            self.up,
            character_shape,
            ShapeCastOptions {
                target_distance: offset,
                stop_at_penetration: false,
                max_time_of_impact: max_height,
                compute_impact_geometry_on_penetration: true,
            },
        )
        .is_some()
        {
            // We can’t go up.
            return None;
        }

        let wall_on = |way: Vector| {
            let (direction, distance) = utils::try_normalize_and_get_length(way, 1.0e-5)?;
            let options = ShapeCastOptions {
                target_distance: offset,
                stop_at_penetration: false,
                max_time_of_impact: distance,
                compute_impact_geometry_on_penetration: true,
            };
            cast_with_margin(
                &queries,
                &shifted_character_pos,
                direction,
                character_shape,
                options,
            )
        };
        // As the move of `WalkStairs`, a way above the step slides along a wall. Else a character
        // in a corner with a step does not take the step, and it shakes there.
        let free_way = |way: Vector| {
            let Some((_, wall)) = wall_on(way) else {
                return Some(way);
            };
            let [_, normal] = self.split_into_components(wall.normal1);
            let normal = normal.try_normalize()?;
            let slide = way + normal * (self.normal_nudge_factor - way.dot(normal));
            (!goes_up && wall_on(slide).is_none()).then_some(slide)
        };
        // The character starts one margin before the step, so a shorter way does not reach it.
        let shortest = 2.0 * offset;
        // As in Jolt, the place for the character is straight into the step. A walk that is nearly
        // along the edge does not come to this place.
        let ahead = if goes_up { direction } else { into_step };
        let place = free_way(ahead * min_width.max(shortest))?;
        let near_walk = walk.clamp_length_max(min_width.max(shortest));
        let step = free_way(near_walk)?;
        if place.dot(into_step) < shortest || step.dot(into_step) <= 0.0 {
            // We don’t have enough room on the stair to stay on it.
            return None;
        }

        // The round end of a character is lower than the edge that it is on, so the contact gives
        // the height of the step.
        let foot = character_shape
            .compute_aabb(character_pos)
            .mins
            .dot(self.up);
        let floor_below = |way: Vector| {
            let start = Pose::from_parts(
                shifted_character_pos.translation + way,
                shifted_character_pos.rotation,
            );
            let options = ShapeCastOptions {
                target_distance: offset,
                stop_at_penetration: false,
                // The gap to a level floor can be a little more than the margin.
                max_time_of_impact: max_height + offset,
                compute_impact_geometry_on_penetration: true,
            };
            cast_to_margin(&queries, &start, -self.up, character_shape, options).filter(
                |(_, floor)| floor.witness1.dot(self.up) - foot <= autostep.max_height.get(),
            )
        };
        let height_at = |way: Vector| Some(max_height - floor_below(way)?.1.time_of_impact);

        // The character can be on the edge of the step at the end of this move, so only the floor
        // at the place tells if the character can stand there.
        let (collider, stand) = floor_below(place).filter(|(_, floor)| {
            angle_with_no_sign(self.up, floor.normal1) <= self.max_slope_climb_angle
        })?;

        // As `WalkStairs` of Jolt Physics (MIT), the character gets the height of the place where
        // this move ends. A higher place is above the floor, and the character falls back.
        let mut way = step;
        let mut height = height_at(step)?;
        if height <= MIN_STEP_HEIGHT {
            let missing = (shortest - step.dot(into_step)).max(0.0);
            let further = step + place * (missing / place.dot(into_step));
            let further_height = height_at(further)?;
            // If this place is also level, the hit is the seam of two floors.
            if further_height > MIN_STEP_HEIGHT {
                if goes_up || wall_on(further).is_some() {
                    return None;
                }
                way = further;
                height = further_height;
            }
        }

        result.translation += self.up * height + way;
        let rise = translation_remaining.dot(self.up);
        *translation_remaining = walk - near_walk;
        if goes_up {
            *translation_remaining += self.up * (rise - height).max(0.0);
        }
        Some(StepFloor {
            collider,
            normal: stand.normal1,
        })
    }
}
