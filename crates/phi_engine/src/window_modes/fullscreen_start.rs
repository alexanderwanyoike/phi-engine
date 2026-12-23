use phi_render::DisplayMode;
use serde::Serialize;

/// A saved video mode that the game goes to at its start, and the id of its monitor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct FullscreenStart {
    pub(crate) monitor: String,
    pub(crate) mode: DisplayMode,
}
