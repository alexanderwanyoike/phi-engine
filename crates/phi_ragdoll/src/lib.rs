//! Ragdolls on the bones of a model. A game turns the plugin on with `ragdoll = true` in
//! `[plugins]` of `phi.toml` (ADR 0025).

mod blend_back;
mod blend_picture;
mod blend_space;
mod first_blend_steps;
mod hanging_parts;
mod new_rigs;
mod physics_pose;
mod powered_drive;
mod ragdoll_plugin;
mod rest_pairs;
mod rig_report;
mod settled;

pub use ragdoll_plugin::RagdollPlugin;
pub use rig_report::{rig_report, RigPartReport, RigReport};
pub use settled::is_settled;
