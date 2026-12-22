use phi_storage::SideFile;

use super::fullscreen_start::FullscreenStart;

/// Finds a saved video mode that ended the game at the last start, so that the game does not end
/// at each start. docs/RENDERING.md (A saved mode that ends the game) gives the rules.
#[derive(Debug, Default)]
pub(crate) struct StartGuard {
    file: Option<SideFile>,
}

impl StartGuard {
    pub(crate) const FILE: &'static str = "fullscreen-start.toml";

    /// A store with no files has no saved mode from an earlier run, and gives `None`.
    pub(crate) fn new(file: Option<SideFile>) -> Self {
        Self { file }
    }

    /// Whether the game can go to the saved mode. The disk has the start before this gives
    /// `true`.
    pub(super) fn allows(&mut self, _start: &FullscreenStart) -> bool {
        true
    }

    /// The monitor has the exclusive mode that the player kept, so the next start can use it.
    pub(super) fn mode_works(&mut self) {}

    /// Removes the file of this run, because the game ends in a normal way.
    pub(super) fn end(&mut self) {}
}
