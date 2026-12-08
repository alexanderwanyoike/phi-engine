use phi_core::{Entity, Vec3};

#[derive(Debug, Default)]
pub struct QueryOptions3D {
    /// None selects all layers. An empty list selects none.
    pub mask: Option<Vec<String>>,
    pub exclude: Vec<Entity>,
    pub include_sensors: bool,
}

#[derive(Debug)]
pub struct RayQuery3D {
    pub from: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
    pub options: QueryOptions3D,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit3D {
    pub entity: Entity,
    pub point: Vec3,
    pub normal: Vec3,
    pub distance: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum PhysicsQueryError {
    #[error("Physics.intersectRay needs a finite origin, such as (0, 0, 0). It got {0:?}.")]
    Origin(Vec3),
    #[error(
        "Physics.intersectRay needs a finite nonzero direction, such as (1, 0, 0). It got {0:?}."
    )]
    Direction(Vec3),
    #[error(
        "Physics.intersectRay needs a finite nonnegative maxDistance, such as 10. It got {0}."
    )]
    Distance(f32),
    #[error("Physics.intersectRay mask has an unknown layer {0:?}. Use a name from physics.layers in phi.toml.")]
    UnknownLayer(String),
}

impl RayQuery3D {
    pub(crate) fn unit_direction(&self) -> Result<Vec3, PhysicsQueryError> {
        if !self.from.is_finite() {
            return Err(PhysicsQueryError::Origin(self.from));
        }
        if !self.direction.is_finite() || self.direction == Vec3::ZERO {
            return Err(PhysicsQueryError::Direction(self.direction));
        }
        if !self.max_distance.is_finite() || self.max_distance < 0.0 {
            return Err(PhysicsQueryError::Distance(self.max_distance));
        }
        let largest = self.direction.abs().max_element();
        Ok((self.direction / largest).normalize())
    }
}
