use phi_core::App;
use phi_render_wgpu::WindowedRenderer;
use thiserror::Error;

/// A function that a browser test runs on a game, in the event loop of the page.
pub type TestHook = Box<dyn FnOnce(&mut App, &mut WindowedRenderer)>;

/// The game has stopped, so it cannot run a test hook.
#[derive(Debug, Error)]
#[error("the game has stopped")]
pub struct GameStopped;
