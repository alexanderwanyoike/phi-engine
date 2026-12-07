mod body;
mod character_body;
mod collider2d;
mod collider3d;
mod validation;

pub use body::{Body, BodyKind};
pub use character_body::CharacterBody;
pub use collider2d::{Collider2D, ColliderShape2D};
pub use collider3d::{Collider3D, ColliderShape3D};

pub(crate) use validation::validate_physics;

fn default_radius() -> f32 {
    0.5
}
