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

use body_3d as body;
use character_move_3d as character_move;
use collider_3d as collider;
use collider_debug_3d as collider_debug;
use compound_colliders_3d as compound_colliders;
use dim_3d as dim;
use physics_3d_plugin as physics_plugin;
use physics_world_3d as physics_world;
use ray_query_3d as ray_query;
use shape_query_3d as shape_query;
use trigger_collector_3d as trigger_collector;

pub use character_move::{
    CharacterMove as CharacterMove3D, CharacterMoveError, CharacterMovement as CharacterMovement3D,
    SlideCollision as SlideCollision3D,
};
pub use physics_plugin::PhysicsPlugin as Physics3DPlugin;
pub use physics_settings::PhysicsSettings;
pub use physics_world::PhysicsWorld as PhysicsWorld3D;
pub use ray_query::{
    PhysicsQueryError, QueryOptions as QueryOptions3D, RayHit as RayHit3D, RayQuery as RayQuery3D,
};
pub use shape_query::{
    ShapeCastQuery as ShapeCastQuery3D, ShapeOverlapQuery as ShapeOverlapQuery3D,
};
