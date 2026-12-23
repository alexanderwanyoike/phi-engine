//! The 3D physics. It compiles the shared files with the 3D module `dim`.

#[path = "body_3d.rs"]
mod body;
#[path = "character_move_3d.rs"]
mod character_move;
#[path = "collider_3d.rs"]
mod collider;
#[path = "collider_debug_3d.rs"]
mod collider_debug;
#[path = "compound_colliders_3d.rs"]
mod compound_colliders;
#[path = "dim_3d.rs"]
mod dim;
#[path = "physics_3d_plugin.rs"]
mod physics_plugin;
#[path = "physics_world_3d.rs"]
mod physics_world;
#[path = "ray_query_3d.rs"]
mod ray_query;
#[path = "shape_query_3d.rs"]
mod shape_query;
#[path = "trigger_collector_3d.rs"]
mod trigger_collector;

#[cfg(test)]
mod collider_debug_tests;
#[cfg(test)]
mod compound_tests;
#[cfg(test)]
mod floor_tests;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod mirror_tests;
#[cfg(test)]
mod parent_tests;
#[cfg(test)]
mod query_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod turning_tests;

pub use character_move::{CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision};
pub use physics_plugin::PhysicsPlugin;
pub use physics_world::PhysicsWorld;
pub use ray_query::{PhysicsQueryError, QueryOptions, RayHit, RayQuery};
pub use shape_query::{ShapeCastQuery, ShapeOverlapQuery};
