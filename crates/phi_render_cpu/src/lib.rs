//! The backend-independent CPU renderer for the Basic level.

mod bloom;
#[cfg(target_arch = "wasm32")]
mod canvas;
mod clip;
mod cpu_images;
mod cpu_renderer;
mod debug_lines;
mod error;
mod hdr_image;
mod image_sprite;
mod lighting;
mod linear_region;
mod particle_axes;
mod particle_quad;
mod particles;
mod paths;
mod post_process;
mod rasterizer;
mod ribbon_segment;
mod ribbons;
mod scene_2d;
mod scene_3d;
mod screen_triangle;
mod shape_sdf;
mod sky;
mod sprite_placement;
mod ui_image;
mod ui_pass;
mod ui_pixel;
#[cfg(not(target_arch = "wasm32"))]
mod windowed;
mod world_quad;

#[cfg(target_arch = "wasm32")]
pub use canvas::CpuCanvasRenderer;
pub use cpu_renderer::CpuRenderer;
pub use error::CpuRenderError;
#[cfg(not(target_arch = "wasm32"))]
pub use windowed::CpuWindowRenderer;
