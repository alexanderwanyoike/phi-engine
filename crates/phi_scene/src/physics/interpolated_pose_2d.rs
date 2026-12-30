use phi_core::{Entity, Transform2D, Vec2, World};

use super::blend_axis::blend_axis;
use super::interpolated_body::{can_teleport_2d, has_interpolated_body_2d};

/// Marks an explicit teleport until physics consumes the new pose.
#[derive(Debug, Clone, Copy)]
pub struct PhysicsTeleport2D;

/// Render-only pose history follows Godot physics interpolation (MIT). The local pose stays authoritative.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterpolatedPose2D {
    pub previous_position: Vec2,
    pub previous_rotation: f32,
    pub current_position: Vec2,
    pub current_rotation: f32,
}

impl InterpolatedPose2D {
    pub fn new(transform: Transform2D) -> Self {
        Self {
            previous_position: transform.position,
            previous_rotation: transform.rotation,
            current_position: transform.position,
            current_rotation: transform.rotation,
        }
    }

    pub fn advance(&mut self, transform: Transform2D, enabled: bool) {
        if enabled {
            self.previous_position = self.current_position;
            self.previous_rotation = self.current_rotation;
            self.current_position = transform.position;
            self.current_rotation = transform.rotation;
        } else {
            *self = Self::new(transform);
        }
    }

    /// Keeps scale and depth and blends rotation along the shortest arc.
    pub fn transform(self, fraction: f32, local: Transform2D) -> Transform2D {
        let delta = self.current_rotation - self.previous_rotation;
        let rotation = if fraction == 1.0 {
            self.current_rotation
        } else {
            self.previous_rotation + Vec2::from_angle(delta).to_angle() * fraction
        };
        Transform2D {
            position: Vec2::new(
                blend_axis(self.previous_position.x, self.current_position.x, fraction),
                blend_axis(self.previous_position.y, self.current_position.y, fraction),
            ),
            rotation,
            ..local
        }
    }
}

pub(crate) fn reset_interpolation_2d(world: &mut World, entity: Entity) -> bool {
    if !can_teleport_2d(world, entity) {
        return false;
    }
    if has_interpolated_body_2d(world, entity) {
        let transform = world
            .get_component::<Transform2D>(entity)
            .copied()
            .unwrap_or_default();
        world.insert_component(entity, InterpolatedPose2D::new(transform));
    }
    world.insert_component(entity, PhysicsTeleport2D);
    true
}

#[cfg(test)]
mod tests {
    use super::InterpolatedPose2D;
    use phi_core::Transform2D;

    #[test]
    fn a_constant_axis_keeps_its_exact_bits_during_a_blend() {
        let mut pose = InterpolatedPose2D::new(Transform2D::from_xy(0.01, 0.01));
        let current = Transform2D::from_xy(0.01, 0.02);
        pose.advance(current, true);
        let shown = pose.transform(0.2, current).position;
        assert_eq!(shown.x.to_bits(), 0.01_f32.to_bits());
    }
}
