use phi_core::Entity;

use crate::dim::{Vect, DIRECTION_EXAMPLE, POSITION_EXAMPLE};

#[derive(Debug, Default)]
pub struct QueryOptions3D {
    /// None selects all layers. An empty list selects none.
    pub mask: Option<Vec<String>>,
    pub exclude: Vec<Entity>,
    pub include_sensors: bool,
}

#[derive(Debug)]
pub struct RayQuery3D {
    pub from: Vect,
    pub direction: Vect,
    pub max_distance: f32,
    pub options: QueryOptions3D,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit3D {
    pub entity: Entity,
    pub point: Vect,
    pub normal: Vect,
    pub distance: f32,
}

#[derive(Debug, thiserror::Error)]
pub enum PhysicsQueryError {
    #[error("{call} needs a finite origin, such as {POSITION_EXAMPLE}. It got {value:?}.")]
    Origin { call: &'static str, value: Vect },
    #[error(
        "{call} needs a finite nonzero direction, such as {DIRECTION_EXAMPLE}. It got {value:?}."
    )]
    Direction { call: &'static str, value: Vect },
    #[error("{call} needs a finite nonnegative maxDistance, such as 10. It got {value}.")]
    Distance { call: &'static str, value: f32 },
    #[error(
        "{call} mask has an unknown layer {name:?}. Use a name from physics.layers in phi.toml."
    )]
    UnknownLayer { call: &'static str, name: String },
    #[error(transparent)]
    Shape(#[from] phi_scene::ScenePhysicsError),
}

impl RayQuery3D {
    pub(crate) fn unit_direction(&self, call: &'static str) -> Result<Vect, PhysicsQueryError> {
        if !self.from.is_finite() {
            return Err(PhysicsQueryError::Origin {
                call,
                value: self.from,
            });
        }
        if !self.direction.is_finite() || self.direction == Vect::ZERO {
            return Err(PhysicsQueryError::Direction {
                call,
                value: self.direction,
            });
        }
        if !self.max_distance.is_finite() || self.max_distance < 0.0 {
            return Err(PhysicsQueryError::Distance {
                call,
                value: self.max_distance,
            });
        }
        let largest = self.direction.abs().max_element();
        Ok((self.direction / largest).normalize())
    }
}
