mod body;
mod body_impulse;
mod body_pose_3d;
mod character_body;
mod collider2d;
mod collider3d;
mod collision_layer_names;
mod fields;
mod validation;
pub use validation::validate_collider_shape_3d;

pub use body::{Body, BodyKind};
pub use body_impulse::{BodyImpulse3D, BodyImpulses3D};
pub use body_pose_3d::{BodyPose3D, BodyPoses3D};
pub use character_body::CharacterBody;
pub use collider2d::{Collider2D, ColliderShape2D};
pub use collider3d::{Collider3D, ColliderShape3D};

pub use collision_layer_names::{CollisionLayerNames, CollisionLayerNamesError};
pub use fields::PhysicsFields;
pub use validation::ScenePhysicsError;
pub(crate) use validation::{validate_collision_layers, validate_physics_fields};

fn default_radius() -> f32 {
    0.5
}
