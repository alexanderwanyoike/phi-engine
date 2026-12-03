use phi_render::RenderError;

use crate::host_renderer::HostRenderer;

#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
use crate::test_hook::TestHook;

/// The events that the window host gets from outside the event loop.
pub(crate) enum HostEvent {
    /// The GPU device is ready, or it did not start.
    RendererReady(Result<Box<HostRenderer>, RenderError>),
    /// The page stops the game.
    #[cfg(target_arch = "wasm32")]
    Stop,
    /// A browser test runs this hook on the game.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    RunTestHook(TestHook),
}
