use phi_core::Entity;
use phi_scene::MotionMode;

use super::super::carrier::{can_carry, carry, motion_at_point};
use super::super::character_controller::{
    CharacterAutostep, CharacterLength, KinematicCharacterController,
};
use super::super::character_move::{
    CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision,
};
use super::super::dim::rapier::dynamics::RigidBodyHandle;
use super::super::dim::rapier::geometry::{
    Collider, ColliderHandle, ContactManifold, Shape, ShapeCastHit,
};
use super::super::dim::rapier::math::{Pose, Vector};
use super::super::dim::rapier::parry::bounding_volume::BoundingVolume;
use super::super::dim::rapier::parry::query::{DefaultQueryDispatcher, PersistentQueryDispatcher};
use super::super::dim::rapier::pipeline::{QueryFilter, QueryPipeline};
use super::super::dim::{is_valid_rotation, rapier_math, Rot, Transform, Vect};
use super::super::flat_face::exact_normals;
use super::super::floating::move_floating;
use super::super::push_out::push_out;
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
        let excepted: Vec<_> = self
            .excepted_pairs
            .others(request.entity)
            .filter_map(|other| {
                let body = self.bodies.get(&other.index)?;
                (body.entity == other).then_some(body.handle)
            })
            .collect();
        let carrier = body.carrier_at(request.position).and_then(|handle| {
            let platform = self.rapier.bodies.get(handle)?;
            let motion = motion_at_point(platform, foot(shape.as_ref(), &pose), request.fixed_dt);
            let entity = Entity::from_u64(platform.user_data as u64);
            let has_old_velocity = self.bodies.get(&entity.index)?.has_old_velocity();
            (!has_old_velocity
                && !excepted.contains(&handle)
                && can_carry(platform, &self.rapier.colliders))
            .then_some((handle, motion))
        });
        let is_first_move = !body.has_moved_in_step();
        let can_touch = |_: ColliderHandle, collider: &Collider| {
            collider
                .parent()
                .is_none_or(|parent| !excepted.contains(&parent))
        };
        let mut filter = QueryFilter::default()
            .exclude_sensors()
            .exclude_rigid_body(body.handle)
            .groups(collider.collision_groups());
        if !excepted.is_empty() {
            filter = filter.predicate(&can_touch);
        }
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
            let push = push_out(&pipeline, shape.as_ref(), &pose, settings.safe_margin);
            let slide = move_floating(
                &pipeline,
                shape.as_ref(),
                &(Pose::from_translation(push) * pose),
                rapier_math::vector(request.velocity * request.fixed_dt),
                settings.safe_margin,
                |handle, hit| {
                    let collision = slide_collision(&pipeline, handle, hit);
                    output.wall_normal = Some(collision.normal);
                    output.collisions.push(collision);
                },
            );
            output.position += Vect::from_array((push + slide).to_array());
            return self.finish_character_move(request, world_rotation, None, Vect::ZERO, output);
        }
        let floor_threshold = floor_dot(settings.floor_max_angle);
        let mut floor_contact = false;
        let mut floor_collider = None;
        let mut walls = Walls::default();
        let movement = controller.move_shape(
            &pipeline,
            shape.as_ref(),
            &pose,
            rapier_math::vector(request.velocity * request.fixed_dt),
            carrier.is_some(),
            |collision, step_floor| {
                let handle = collision.handle;
                let collision = slide_collision(&pipeline, handle, &collision.hit);
                let normal = collision.normal;
                if let Some(step) = step_floor {
                    // The place on the step gives the floor, because a round end on the edge has
                    // a steep normal, and the character then loses its floor and its platform.
                    if grounded_move {
                        output.floor_normal = Some(Vect::from_array(step.normal.to_array()));
                        floor_collider = Some(step.collider);
                        floor_contact = true;
                    }
                } else if normal.y >= floor_threshold {
                    output.floor_normal = Some(normal);
                    floor_collider = Some(handle);
                    floor_contact = true;
                    if !grounded_move {
                        slide_velocity(&mut output.velocity, normal);
                    }
                } else if normal.y <= -floor_threshold {
                    output.on_ceiling = true;
                    slide_velocity(&mut output.velocity, normal);
                } else {
                    output.wall_normal = Some(normal);
                    walls.add(handle, normal, 0.0);
                    slide_on_wall(&mut output.velocity, normal);
                }
                output.collisions.push(collision);
            },
        );
        let end = Pose::from_translation(movement.translation) * pose;
        output.position += Vect::from_array(movement.translation.to_array());
        if output.floor_normal.is_none() {
            if let Some(floor) = walls.floor(floor_threshold) {
                output.floor_normal = Some(floor.normal);
                floor_collider = floor.collider;
                output.wall_normal = None;
                floor_contact = true;
            }
        }
        if movement.grounded && output.floor_normal.is_none() && grounded_move {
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
                floor_collider = floor.collider;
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
        let mut carried = Vect::ZERO;
        if let Some((platform, motion)) = carrier {
            if is_first_move {
                let shape = shape.as_ref();
                let margin = settings.safe_margin;
                let hit_other = |handle, hit: &ShapeCastHit| {
                    let collision = slide_collision(&pipeline, handle, hit);
                    output.add_carry_hit(collision, floor_threshold);
                };
                let translation =
                    carry(&pipeline, platform, shape, &end, motion, margin, hit_other);
                carried = Vect::from_array(translation.to_array());
                output.position += carried;
            }
            // As in Godot, a character that ends its move with no floor and no wall left the
            // platform.
            if output.floor_normal.is_none() && output.wall_normal.is_none() {
                output.velocity += Vect::from_array(motion.to_array()) / request.fixed_dt;
            }
        }
        let carrier = floor_collider
            .and_then(|handle| self.rapier.colliders.get(handle)?.parent())
            .filter(|handle| self.rapier.bodies[*handle].is_kinematic());
        self.finish_character_move(request, world_rotation, carrier, carried, output)
    }

    /// Keeps the world pose and the platform of the move for the body, and gives the position in
    /// the script mirror.
    fn finish_character_move(
        &mut self,
        request: &CharacterMove,
        world_rotation: Rot,
        carrier: Option<RigidBodyHandle>,
        carried: Vect,
        mut output: CharacterMovement,
    ) -> Result<CharacterMovement, CharacterMoveError> {
        let character = self
            .bodies
            .get_mut(&request.entity.index)
            .ok_or(CharacterMoveError::MissingCharacter(request.entity))?;
        output.position = character.remember_character_move(
            request.position,
            carried,
            output.position,
            world_rotation,
            request.rotation,
            carrier,
        );
        Ok(output)
    }
}

fn slide_collision(
    pipeline: &QueryPipeline<'_>,
    handle: ColliderHandle,
    hit: &ShapeCastHit,
) -> SlideCollision {
    SlideCollision {
        entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
        point: Vect::from_array(hit.witness1.to_array()),
        normal: Vect::from_array(hit.normal1.to_array()),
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

/// The lowest point of the shape, in the middle of its bounds.
fn foot(shape: &dyn Shape, pose: &Pose) -> Vector {
    let bounds = shape.compute_aabb(pose);
    let mut foot = bounds.center();
    foot.y = bounds.mins.y;
    foot
}

struct FloorContact {
    normal: Vect,
    distance: f32,
    collider: Option<ColliderHandle>,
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
    for (handle, collider) in colliders {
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
            // The collider is first. On a nearly level floor, the foot of the character is also a
            // face near this normal.
            let (normal, _) = exact_normals(
                &collider.position().inv_mul(pose),
                collider.shape(),
                shape,
                manifold.local_n2,
                manifold.local_n1,
            );
            let normal = Vect::from_array((collider.position().rotation * normal).to_array());
            let distance = manifold
                .points
                .iter()
                .map(|point| point.dist)
                .filter(|distance| *distance <= prediction)
                .min_by(f32::total_cmp);
            if normal.y < floor_threshold {
                if let Some(distance) = distance {
                    if normal.y > -floor_threshold {
                        walls.add(handle, normal, distance);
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
                        collider: Some(handle),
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
    last: Option<ColliderHandle>,
}

impl Walls {
    fn add(&mut self, collider: ColliderHandle, normal: Vect, distance: f32) {
        self.sum += normal;
        self.count += 1;
        self.distance = self.distance.max(distance);
        self.last = Some(collider);
    }

    fn floor(&self, floor_threshold: f32) -> Option<FloorContact> {
        let normal = self.sum.normalize_or_zero();
        (self.count >= 2 && normal.y >= floor_threshold).then_some(FloorContact {
            normal,
            distance: self.distance,
            collider: self.last,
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
