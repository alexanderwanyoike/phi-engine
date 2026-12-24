use phi_core::Entity;
use phi_scene::MotionMode;

use super::super::character_controller::{
    CharacterAutostep, CharacterLength, KinematicCharacterController,
};
use super::super::character_move::{
    CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision,
};
use super::super::dim::rapier::geometry::{ContactManifold, Shape};
use super::super::dim::rapier::math::{Pose, Vector};
use super::super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::super::dim::rapier::parry::query::{DefaultQueryDispatcher, PersistentQueryDispatcher};
use super::super::dim::rapier::pipeline::{QueryFilter, QueryPipeline};
use super::super::dim::{is_valid_rotation, rapier_math, Rot, Transform, Vect};
use super::super::floating::move_floating;
use super::PhysicsWorld;

impl PhysicsWorld {
    /// Computes character movement against the current query snapshot.
    pub fn move_and_slide(
        &mut self,
        request: &CharacterMove,
    ) -> Result<CharacterMovement, CharacterMoveError> {
        if !request.position.is_finite() {
            return Err(CharacterMoveError::InvalidPosition(request.position));
        }
        if !request.velocity.is_finite() {
            return Err(CharacterMoveError::InvalidVelocity(request.velocity));
        }
        if !is_valid_rotation(request.rotation) {
            return Err(CharacterMoveError::InvalidRotation(request.rotation));
        }
        let settings = request.settings;
        settings.validate()?;
        if !request.fixed_dt.is_finite() || request.fixed_dt <= 0.0 {
            return Err(CharacterMoveError::InvalidFixedDt(request.fixed_dt));
        }
        let missing = || CharacterMoveError::MissingCharacter(request.entity);
        let body = self
            .bodies
            .get(&request.entity.index)
            .filter(|body| body.entity == request.entity && body.is_character)
            .ok_or_else(missing)?;
        let (world_position, world_rotation) =
            body.character_world_pose(request.position, request.rotation);
        let collider = body
            .own_collider()
            .and_then(|handle| self.rapier.colliders.get(handle))
            .ok_or_else(missing)?;
        let shape = collider.shared_shape().clone();
        let local_pose = collider
            .position_wrt_parent()
            .copied()
            .unwrap_or(Pose::IDENTITY);
        let pose = rapier_math::pose(Transform {
            position: world_position,
            rotation: world_rotation,
            ..Default::default()
        }) * local_pose;
        // Like Godot's move_and_slide (MIT), a move that does not go up keeps its velocity along
        // the floor, and a floor contact removes only the vertical velocity. A slide on a floor
        // normal turns an uphill velocity down, and a shape-cast normal can tilt by 20 degrees on
        // a flat floor. Either one leaves vertical velocity that turns off the ground snap and
        // prediction of the next move, or a horizontal drift after a landing on a slope.
        let grounded_move = request.velocity.y <= 0.0;
        let controller = KinematicCharacterController {
            offset: CharacterLength::Absolute(settings.safe_margin),
            max_slope_climb_angle: settings.floor_max_angle,
            min_slope_slide_angle: settings.floor_max_angle,
            autostep: (settings.max_step_height > 0.0).then_some(CharacterAutostep {
                max_height: CharacterLength::Absolute(settings.max_step_height),
                min_width: CharacterLength::Absolute(settings.min_step_width),
                include_dynamic_bodies: true,
            }),
            snap_to_ground: (settings.floor_snap_length > 0.0 && grounded_move)
                .then_some(CharacterLength::Absolute(settings.floor_snap_length)),
            ..Default::default()
        };
        let filter = QueryFilter::default()
            .exclude_sensors()
            .exclude_rigid_body(body.handle)
            .groups(collider.collision_groups());
        let pipeline = self.query_pipeline(filter);
        let mut output = CharacterMovement {
            position: world_position,
            velocity: request.velocity,
            floor_normal: None,
            wall_normal: None,
            on_ceiling: false,
            collisions: Vec::new(),
        };
        if settings.motion_mode == MotionMode::Floating {
            // As in grounded mode, a push out of an overlap is not a hit.
            let push = KinematicCharacterController {
                offset: CharacterLength::Absolute(settings.safe_margin),
                autostep: None,
                snap_to_ground: None,
                ..Default::default()
            }
            .move_shape(
                request.fixed_dt,
                &pipeline,
                shape.as_ref(),
                &pose,
                Vector::ZERO,
                |_| {},
            )
            .translation;
            let slide = move_floating(
                &pipeline,
                shape.as_ref(),
                &(Pose::from_translation(push) * pose),
                rapier_math::vector(request.velocity * request.fixed_dt),
                settings.safe_margin,
                |handle, hit| {
                    let normal = Vect::from_array(hit.normal1.to_array());
                    output.wall_normal = Some(normal);
                    output.collisions.push(SlideCollision {
                        entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
                        point: Vect::from_array(hit.witness1.to_array()),
                        normal,
                    });
                },
            );
            output.position += Vect::from_array((push + slide).to_array());
            return self.finish_character_move(request, world_rotation, output);
        }
        let floor_threshold = floor_dot(settings.floor_max_angle);
        let mut floor_contact = false;
        let mut walls = Walls::default();
        let movement = controller.move_shape(
            request.fixed_dt,
            &pipeline,
            shape.as_ref(),
            &pose,
            rapier_math::vector(request.velocity * request.fixed_dt),
            |collision| {
                let normal = Vect::from_array(collision.hit.normal1.to_array());
                if normal.y >= floor_threshold {
                    output.floor_normal = Some(normal);
                    floor_contact = true;
                    if !grounded_move {
                        slide_velocity(&mut output.velocity, normal);
                    }
                } else if normal.y <= -floor_threshold {
                    output.on_ceiling = true;
                    slide_velocity(&mut output.velocity, normal);
                } else {
                    output.wall_normal = Some(normal);
                    walls.add(normal, 0.0);
                    slide_on_wall(&mut output.velocity, normal);
                }
                output.collisions.push(SlideCollision {
                    entity: Entity::from_u64(pipeline.colliders[collision.handle].user_data as u64),
                    point: Vect::from_array(collision.hit.witness1.to_array()),
                    normal,
                });
            },
        );
        output.position += Vect::from_array(movement.translation.to_array());
        if output.floor_normal.is_none() {
            if let Some(floor) = walls.floor(floor_threshold) {
                output.floor_normal = Some(floor.normal);
                output.wall_normal = None;
                floor_contact = true;
            }
        }
        if movement.grounded && output.floor_normal.is_none() && grounded_move {
            let end = Pose::from_translation(movement.translation) * pose;
            let contact_distance = settings.safe_margin + controller.normal_nudge_factor;
            if let Some(floor) = find_floor_contact(
                &pipeline,
                shape.as_ref(),
                &end,
                settings.safe_margin,
                contact_distance,
                floor_threshold,
            )? {
                output.floor_normal = Some(floor.normal);
                if floor.from_walls {
                    output.wall_normal = None;
                }
                // Ground prediction can precede actual contact. Only a contact removes velocity.
                if floor.distance <= contact_distance {
                    floor_contact = true;
                }
            }
        }
        if floor_contact && grounded_move {
            output.velocity.y = 0.0;
        }
        self.finish_character_move(request, world_rotation, output)
    }

    /// Keeps the world pose of the move for the body, and gives the position in the script mirror.
    fn finish_character_move(
        &mut self,
        request: &CharacterMove,
        world_rotation: Rot,
        mut output: CharacterMovement,
    ) -> Result<CharacterMovement, CharacterMoveError> {
        let character = self
            .bodies
            .get_mut(&request.entity.index)
            .ok_or(CharacterMoveError::MissingCharacter(request.entity))?;
        output.position =
            character.remember_character_move(output.position, world_rotation, request.rotation);
        Ok(output)
    }
}

fn slide_velocity(velocity: &mut Vect, normal: Vect) {
    let inward = velocity.dot(normal);
    if inward < 0.0 {
        *velocity -= inward * normal;
    }
}

/// Like Godot's move_and_slide with floor_block_on_wall (MIT), a wall keeps the vertical velocity.
/// A slide on the normal of a steep slope turns a walk into it into an upward velocity, and the
/// next move then climbs the slope.
fn slide_on_wall(velocity: &mut Vect, normal: Vect) {
    if velocity.y > 0.0 {
        let mut slid = *velocity;
        slide_velocity(&mut slid, normal);
        *velocity = slid.with_y(velocity.y);
    } else {
        slide_velocity(velocity, normal.with_y(0.0).normalize_or_zero());
    }
}

struct FloorContact {
    normal: Vect,
    distance: f32,
    from_walls: bool,
}

fn find_floor_contact(
    pipeline: &QueryPipeline<'_>,
    shape: &dyn Shape,
    pose: &Pose,
    margin: f32,
    contact_distance: f32,
    floor_threshold: f32,
) -> Result<Option<FloorContact>, CharacterMoveError> {
    // Rapier's ground prediction uses contact manifolds within the offset plus 0.05 (Apache-2.0).
    let prediction = margin + 0.05;
    let bounds = shape.compute_aabb(pose).loosened(prediction);
    let mut colliders: Vec<_> = pipeline.intersect_aabb_conservative(bounds).collect();
    colliders.sort_by_key(|(_, collider)| Entity::from_u64(collider.user_data as u64).index);
    let mut manifolds: Vec<ContactManifold> = Vec::new();
    let mut floor = None::<FloorContact>;
    let mut walls = Walls::default();
    for (_, collider) in colliders {
        manifolds.clear();
        DefaultQueryDispatcher
            .contact_manifolds(
                &pose.inv_mul(collider.position()),
                shape,
                collider.shape(),
                prediction,
                &mut manifolds,
                &mut None,
            )
            .map_err(|_| {
                CharacterMoveError::UnsupportedGroundContact(Entity::from_u64(
                    collider.user_data as u64,
                ))
            })?;
        for manifold in &manifolds {
            let normal = Vect::from_array((-(pose.rotation * manifold.local_n1)).to_array());
            let distance = manifold
                .points
                .iter()
                .map(|point| point.dist)
                .filter(|distance| *distance <= prediction)
                .min_by(f32::total_cmp);
            if normal.y < floor_threshold {
                if let Some(distance) = distance {
                    if normal.y > -floor_threshold {
                        walls.add(normal, distance);
                    }
                }
                continue;
            }
            if let Some(distance) = distance {
                if floor.as_ref().is_none_or(|best| {
                    let contact = distance <= contact_distance;
                    let best_contact = best.distance <= contact_distance;
                    (contact && !best_contact)
                        || (contact == best_contact
                            && (normal.y > best.normal.y
                                || (normal.y == best.normal.y && distance < best.distance)))
                }) {
                    floor = Some(FloorContact {
                        normal,
                        distance,
                        from_walls: false,
                    });
                }
            }
        }
    }
    Ok(floor.or_else(|| walls.floor(floor_threshold)))
}

/// Like Godot's `_set_collision_direction` (MIT), two or more walls whose normals add up to a
/// floor normal are a floor. Else a character in a V of two steep slopes has no floor, and its
/// fall speed grows in each step.
#[derive(Default)]
struct Walls {
    sum: Vect,
    count: u32,
    distance: f32,
}

impl Walls {
    fn add(&mut self, normal: Vect, distance: f32) {
        self.sum += normal;
        self.count += 1;
        self.distance = self.distance.max(distance);
    }

    fn floor(&self, floor_threshold: f32) -> Option<FloorContact> {
        let normal = self.sum.normalize_or_zero();
        (self.count >= 2 && normal.y >= floor_threshold).then_some(FloorContact {
            normal,
            distance: self.distance,
            from_walls: true,
        })
    }
}

fn floor_dot(angle: f32) -> f32 {
    libm::cosf(angle)
}

#[cfg(test)]
mod tests {
    use super::floor_dot;

    #[test]
    fn the_floor_threshold_uses_deterministic_cosine_bits() {
        // libm gives these bits for an angle where the host cosine differs.
        let angle = f32::from_bits(1061752954);
        assert_eq!(floor_dot(angle).to_bits(), 1060439171);
    }
}
