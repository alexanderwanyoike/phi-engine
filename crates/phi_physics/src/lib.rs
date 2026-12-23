//! Fixed-step physics for scene bodies and colliders.

mod dim3;
mod physics_settings;

pub use dim3::{
    CharacterMove as CharacterMove3D, CharacterMoveError, CharacterMovement as CharacterMovement3D,
    PhysicsPlugin as Physics3DPlugin, PhysicsQueryError, PhysicsWorld as PhysicsWorld3D,
    QueryOptions as QueryOptions3D, RayHit as RayHit3D, RayQuery as RayQuery3D,
    ShapeCastQuery as ShapeCastQuery3D, ShapeOverlapQuery as ShapeOverlapQuery3D,
    SlideCollision as SlideCollision3D,
};
pub use physics_settings::PhysicsSettings;
