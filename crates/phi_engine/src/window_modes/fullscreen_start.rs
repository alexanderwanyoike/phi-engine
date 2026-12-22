use phi_render::DisplayMode;
use serde::{Deserialize, Serialize};

/// A saved video mode that the game goes to at its start, and the id of its monitor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FullscreenStart {
    pub(crate) monitor: String,
    pub(crate) mode: DisplayMode,
}
