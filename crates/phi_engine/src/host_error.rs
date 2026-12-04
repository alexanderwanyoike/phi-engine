use phi_render_wgpu::RenderError;
use thiserror::Error;
use winit::error::EventLoopError;

/// The reason that a game in a window host stopped or did not start.
#[derive(Debug, Error)]
pub enum HostError {
    #[error("the graphics did not start: {0}")]
    Graphics(#[from] RenderError),
    #[error("a script failed: {0}")]
    Script(String),
    #[error("the event loop did not start: {0}")]
    EventLoop(#[from] EventLoopError),
}
