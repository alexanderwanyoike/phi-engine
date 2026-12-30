//! Cloth on a grid of bones of a model. A game turns the plugin on with `cloth = true` in
//! `[plugins]` of `phi.toml` (ADR 0026).

mod cloth_plugin;
mod cloth_rest;
#[cfg(test)]
mod follow_cloth_tests;
mod rest_shape;
#[cfg(test)]
mod rest_shape_tests;
mod start_new_cloth;
mod target_pins;

pub use cloth_plugin::ClothPlugin;
