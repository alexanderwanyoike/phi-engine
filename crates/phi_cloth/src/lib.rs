//! Cloth on a grid of bones of a model. A game turns the plugin on with `cloth = true` in
//! `[plugins]` of `phi.toml` (ADR 0026).

mod body_above;
mod change_cloth;
mod cloth_plugin;
mod cloth_rest;
mod follow_cloth;
#[cfg(test)]
mod follow_cloth_tests;
mod follow_new_rig;
mod followed_body;
#[cfg(test)]
mod followed_body_tests;
mod free_bone_rest;
mod grid_frame;
mod piece_build;
mod piece_scale;
mod pins;
mod rest_shape;
#[cfg(test)]
mod rest_shape_tests;
mod shape_source;
mod start_new_cloth;

pub use cloth_plugin::ClothPlugin;
