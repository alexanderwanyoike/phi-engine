use phi_core::{Entity, Transform3D, Vec3};
use rapier3d::control::{CharacterLength, KinematicCharacterController};
use rapier3d::math::{Pose, Vector};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::pipeline::QueryFilter;

use super::PhysicsWorld3D;
use crate::{
    rapier_math, CharacterMove3D, CharacterMoveError, CharacterMovement3D, SlideCollision3D,
};

impl PhysicsWorld3D {
    /// Computes character movement against the current query snapshot.
    pub fn move_and_slide(
        &mut self,
        request: &CharacterMove3D,
    ) -> Result<CharacterMovement3D, CharacterMoveError> {
        if !request.position.is_finite() {
            return Err(CharacterMoveError::InvalidPosition(request.position));
        }
        if !request.velocity.is_finite() {
            return Err(CharacterMoveError::InvalidVelocity(request.velocity));
        }
        if !request.rotation.is_normalized() {
            return Err(CharacterMoveError::InvalidRotation(request.rotation));
        }
        if !request.safe_margin.is_finite() || request.safe_margin <= 0.0 {
            return Err(CharacterMoveError::InvalidSafeMargin(request.safe_margin));
        }
        if !request.floor_max_angle.is_finite()
            || !(0.0..=std::f32::consts::FRAC_PI_2).contains(&request.floor_max_angle)
        {
            return Err(CharacterMoveError::InvalidFloorMaxAngle(
                request.floor_max_angle,
            ));
        }
        if !request.fixed_dt.is_finite() || request.fixed_dt <= 0.0 {
            return Err(CharacterMoveError::InvalidFixedDt(request.fixed_dt));
        }
        let missing = || CharacterMoveError::MissingCharacter(request.entity);
        let body = self
            .bodies
            .get(&request.entity.index)
            .filter(|body| body.entity == request.entity && body.is_character)
            .ok_or_else(missing)?;
        let collider = self.rapier.bodies[body.handle]
            .colliders()
            .first()
            .and_then(|handle| self.rapier.colliders.get(*handle))
            .ok_or_else(missing)?;
        let shape = collider.shared_shape().clone();
        let local_pose = collider
            .position_wrt_parent()
            .copied()
            .unwrap_or(Pose::IDENTITY);
        let pose = rapier_math::pose(Transform3D {
            position: request.position,
            rotation: request.rotation,
            scale: Vec3::ONE,
        }) * local_pose;
        let controller = KinematicCharacterController {
            offset: CharacterLength::Absolute(request.safe_margin),
            max_slope_climb_angle: request.floor_max_angle,
            min_slope_slide_angle: request.floor_max_angle,
            snap_to_ground: None,
            ..Default::default()
        };
        let filter = QueryFilter::default()
            .exclude_sensors()
            .exclude_rigid_body(body.handle)
            .groups(collider.collision_groups());
        let pipeline = self.query_pipeline(filter);
        let mut output = CharacterMovement3D {
            position: request.position,
            velocity: request.velocity,
            floor_normal: None,
            wall_normal: None,
            on_ceiling: false,
            collisions: Vec::new(),
        };
        let floor_threshold = floor_dot(request.floor_max_angle);
        let movement = controller.move_shape(
            request.fixed_dt,
            &pipeline,
            shape.as_ref(),
            &pose,
            rapier_math::vector(request.velocity * request.fixed_dt),
            |collision| {
                let normal = Vec3::from_array(collision.hit.normal1.to_array());
                if normal.y >= floor_threshold {
                    output.floor_normal = Some(normal);
                } else if normal.y <= -floor_threshold {
                    output.on_ceiling = true;
                } else {
                    output.wall_normal = Some(normal);
                }
                let inward = output.velocity.dot(normal);
                if inward < 0.0 {
                    output.velocity -= inward * normal;
                }
                output.collisions.push(SlideCollision3D {
                    entity: Entity::from_u64(pipeline.colliders[collision.handle].user_data as u64),
                    point: Vec3::from_array(collision.hit.witness1.to_array()),
                    normal,
                });
            },
        );
        output.position += Vec3::from_array(movement.translation.to_array());
        if movement.grounded && output.floor_normal.is_none() && request.velocity.y <= 0.0 {
            // Rapier reports a grounded contact even when there is no movement into the floor.
            let end = Pose::from_translation(movement.translation) * pose;
            if let Some((_, hit)) = pipeline.cast_shape(
                &end,
                -Vector::Y,
                shape.as_ref(),
                ShapeCastOptions {
                    max_time_of_impact: request.safe_margin + 0.05,
                    target_distance: request.safe_margin,
                    stop_at_penetration: true,
                    compute_impact_geometry_on_penetration: true,
                },
            ) {
                let normal = Vec3::from_array(hit.normal1.to_array());
                if normal.y >= floor_threshold {
                    output.floor_normal = Some(normal);
                }
            }
        }
        Ok(output)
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
