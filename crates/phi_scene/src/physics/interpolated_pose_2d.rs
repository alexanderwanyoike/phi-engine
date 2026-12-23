use phi_core::{Transform2D, Vec2};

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
            position: if self.previous_position == self.current_position {
                self.current_position
            } else {
                self.previous_position.lerp(self.current_position, fraction)
            },
            rotation,
            ..local
        }
    }
}
