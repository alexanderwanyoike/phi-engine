//! Fixed-step physics for scene bodies and colliders.

mod body_3d;
mod collider_3d;
mod collider_debug_3d;
mod physics_3d_plugin;
mod physics_settings;
mod physics_world_3d;
mod rapier_math;
mod trigger_collector_3d;

pub use physics_3d_plugin::Physics3DPlugin;
pub use physics_settings::PhysicsSettings;
