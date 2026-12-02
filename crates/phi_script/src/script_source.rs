#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// The place that a game gets its scripts from. Each target has one place.
#[derive(Debug, Clone)]
pub enum ScriptSource {
    /// The entry file of the scripts. The runtime bundles it, and loads it again after each change.
    #[cfg(not(target_arch = "wasm32"))]
    Watched(PathBuf),
    /// The script bundle that the page loaded before the game started. It does not load again.
    #[cfg(target_arch = "wasm32")]
    Page,
}
