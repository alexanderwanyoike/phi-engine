#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::{RenderError, WindowedRenderer};

#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
use crate::test_hook::TestHook;

/// The events that the window host gets from outside the event loop.
pub(crate) enum HostEvent {
    /// The GPU device is ready, or it did not start.
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    RendererReady(Result<Box<WindowedRenderer>, RenderError>),
    /// An RPC request waits for its answer.
    #[cfg(feature = "live_tools")]
    RpcRequest,
    #[cfg(target_arch = "wasm32")]
    PointerLock(crate::pointer_lock_change::PointerLockChange),
    /// The browser started or left fullscreen.
    #[cfg(target_arch = "wasm32")]
    FullscreenChanged,
    /// The browser does not start fullscreen.
    #[cfg(target_arch = "wasm32")]
    FullscreenRefused,
    /// The page stops the game.
    #[cfg(target_arch = "wasm32")]
    Stop,
    /// A browser test runs this hook on the game.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    RunTestHook(TestHook),
}
