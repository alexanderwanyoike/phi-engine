use phi_core::App;
use phi_render::FrameRenderer;

use crate::HostError;
use thiserror::Error;

/// A function that a browser test runs on a game, in the event loop of the page.
pub type TestHook = Box<dyn FnOnce(&mut App, &mut dyn FrameRenderer<Error = HostError>)>;

/// The game has stopped, so it cannot run a test hook.
#[derive(Debug, Error)]
#[error("the game has stopped")]
pub struct GameStopped;
