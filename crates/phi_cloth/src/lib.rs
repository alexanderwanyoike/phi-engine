//! Cloth on a grid of bones of a model. A game turns the plugin on with `cloth = true` in
//! `[plugins]` of `phi.toml` (ADR 0026).

mod cloth_plugin;
mod cloth_rest;
mod new_pieces;
mod rest_shape;
mod target_pins;

pub use cloth_plugin::ClothPlugin;
