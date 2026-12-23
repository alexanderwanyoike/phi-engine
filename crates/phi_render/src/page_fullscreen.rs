use std::time::Duration;

/// The fullscreen state of the page that has the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PageFullscreen {
    /// The browser shows the game in fullscreen now.
    pub(crate) is_active: bool,
    /// The browser refused the last request, so the page does not ask again until the player
    /// does.
    pub(crate) is_refused: bool,
    /// The full wait of the last change. It starts again when the browser enters fullscreen.
    pub(crate) wait: Duration,
}
