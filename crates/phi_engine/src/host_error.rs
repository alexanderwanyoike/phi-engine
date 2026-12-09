#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::RenderError;
use thiserror::Error;
use winit::error::EventLoopError;

/// The reason that a game in a window host stopped or did not start.
#[derive(Debug, Error)]
pub enum HostError {
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    #[error("the graphics did not start: {0}")]
    Graphics(#[from] RenderError),
    #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
    #[error("the CPU graphics did not start: {0}")]
    CpuGraphics(#[from] phi_render_cpu::CpuRenderError),
    #[error("a script failed: {0}")]
    Script(String),
    #[cfg(target_arch = "wasm32")]
    #[error("the pointer lock did not start: {0}")]
    PointerLock(String),
    #[error("the event loop did not start: {0}")]
    EventLoop(#[from] EventLoopError),
}
