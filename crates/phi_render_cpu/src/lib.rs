//! The backend-independent CPU renderer for the Basic level.

mod bloom;
mod clip;
mod cpu_renderer;
mod error;
mod hdr_image;
mod lighting;
mod paths;
mod post_process;
mod rasterizer;
mod scene_2d;
mod scene_3d;
mod ui_pass;
#[cfg(not(target_arch = "wasm32"))]
mod windowed;

pub use cpu_renderer::CpuRenderer;
pub use error::CpuRenderError;
#[cfg(not(target_arch = "wasm32"))]
pub use windowed::CpuWindowRenderer;
