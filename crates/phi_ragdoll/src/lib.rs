//! Ragdolls on the bones of a model. A game turns the plugin on with `ragdoll = true` in
//! `[plugins]` of `phi.toml` (ADR 0025).

mod ragdoll_plugin;
mod rest_pairs;

pub use ragdoll_plugin::RagdollPlugin;
