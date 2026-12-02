use phi_render::{RenderError, WindowedRenderer};

/// The events that the window host gets from outside the event loop.
pub(crate) enum HostEvent {
    /// The GPU device is ready, or it did not start.
    RendererReady(Result<Box<WindowedRenderer>, RenderError>),
    /// The page stops the game.
    #[cfg(target_arch = "wasm32")]
    Stop,
}
