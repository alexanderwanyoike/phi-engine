//! Cloth on a grid of bones of a model. A game turns the plugin on with `cloth = true` in
//! `[plugins]` of `phi.toml` (ADR 0026).

mod cloth_plugin;

pub use cloth_plugin::ClothPlugin;
