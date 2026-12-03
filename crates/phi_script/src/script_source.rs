#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
use crate::bun::require_bun;
#[cfg(not(target_arch = "wasm32"))]
use crate::transpile::is_typescript;
#[cfg(not(target_arch = "wasm32"))]
use crate::ScriptError;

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

#[cfg(not(target_arch = "wasm32"))]
impl ScriptSource {
    /// Fails when a program that the scripts need is missing. A run checks this before its
    /// window opens, because a change to a script cannot fix it.
    pub fn require_tools(&self) -> Result<(), ScriptError> {
        let Self::Watched(entry_path) = self;
        if is_typescript(entry_path) {
            require_bun()?;
        }
        Ok(())
    }
}
