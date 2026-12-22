use serde::Serialize;

use crate::window_mode::WindowMode;

/// The display values that the target can change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DisplaySupport {
    pub window_modes: Vec<WindowMode>,
    /// The player can select an exclusive fullscreen mode from the list of modes.
    pub modes: bool,
    /// The game can set the size of its window.
    pub sizes: bool,
    pub monitors: bool,
    pub vsync: bool,
    pub frame_limit: bool,
}
