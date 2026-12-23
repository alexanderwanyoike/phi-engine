//! The 2D physics. It compiles the shared files with the 2D module `dim`.

// A file that comes from `#[path]` looks for its child modules in its own folder. So the shared
// files and `dim_2d.rs` name each child with an explicit path.
#[path = "shared/body.rs"]
mod body;
#[path = "shared/character_move.rs"]
mod character_move;
#[path = "shared/collider.rs"]
mod collider;
#[path = "shared/collider_debug.rs"]
mod collider_debug;
#[path = "shared/compound_colliders.rs"]
mod compound_colliders;
#[path = "dim/dim_2d.rs"]
mod dim;
#[path = "shared/physics_plugin.rs"]
mod physics_plugin;
#[path = "shared/physics_world.rs"]
mod physics_world;
#[path = "shared/ray_query.rs"]
mod ray_query;
#[path = "shared/shape_query.rs"]
mod shape_query;
#[path = "shared/trigger_collector.rs"]
mod trigger_collector;

#[cfg(test)]
mod absent_collider_tests;
#[cfg(test)]
mod angle_tests;
#[cfg(test)]
mod part_tests;

pub use character_move::{CharacterMove, CharacterMoveError, CharacterMovement, SlideCollision};
pub use physics_plugin::PhysicsPlugin;
pub use physics_world::PhysicsWorld;
pub use ray_query::{PhysicsQueryError, QueryOptions, RayHit, RayQuery};
pub use shape_query::{ShapeCastQuery, ShapeOverlapQuery};
