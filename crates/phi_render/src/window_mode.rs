use serde::{Deserialize, Serialize};

/// How the desktop window covers the display.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowMode {
    /// A window with a frame, of the size in `phi.toml`.
    #[default]
    Windowed,
    /// A window with no frame that covers the display, at the video mode of the display.
    Borderless,
    /// The game has the display, at the video mode with the size and refresh rate of the
    /// display. Where the system has no such mode, it is the same as `Borderless`.
    Fullscreen,
}
