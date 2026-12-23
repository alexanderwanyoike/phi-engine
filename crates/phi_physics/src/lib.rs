//! Fixed-step physics for scene bodies and colliders.

mod body_3d;
mod character_move_3d;
mod collider_3d;
mod collider_debug_3d;
mod compound_colliders_3d;
mod dim_3d;
mod physics_3d_plugin;
mod physics_settings;
mod physics_world_3d;
mod ray_query_3d;
mod shape_query_3d;
mod trigger_collector_3d;

use dim_3d as dim;

pub use character_move_3d::{
    CharacterMove as CharacterMove3D, CharacterMoveError, CharacterMovement as CharacterMovement3D,
    SlideCollision as SlideCollision3D,
};
pub use physics_3d_plugin::PhysicsPlugin as Physics3DPlugin;
pub use physics_settings::PhysicsSettings;
pub use physics_world_3d::PhysicsWorld as PhysicsWorld3D;
pub use ray_query_3d::{
    PhysicsQueryError, QueryOptions as QueryOptions3D, RayHit as RayHit3D, RayQuery as RayQuery3D,
};
pub use shape_query_3d::{
    ShapeCastQuery as ShapeCastQuery3D, ShapeOverlapQuery as ShapeOverlapQuery3D,
};
