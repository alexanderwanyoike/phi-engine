use std::io;

use phi_render::DisplayMode;
use phi_storage::SideFile;

use super::fullscreen_start::FullscreenStart;

/// Finds a saved video mode that ended the game at an earlier start, so that the game does not
/// end at each start. docs/RENDERING.md (A saved mode that ends the game) gives the rules.
#[derive(Debug, Default)]
pub(crate) struct StartGuard {
    file: Option<SideFile>,
    state: GuardState,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum GuardState {
    #[default]
    NoFile,
    /// A start of an earlier run wrote the file and did not end.
    Earlier,
    /// This run wrote the file, and its start did not end.
    Own,
    /// The system refused to delete the file. The end of the game tries again.
    NotDeleted,
}

impl StartGuard {
    pub(crate) const FILE: &'static str = "fullscreen-start.toml";

    /// A store with no files has no saved mode from an earlier run, and gives `None`.
    pub(crate) fn new(file: Option<SideFile>) -> Self {
        let state = match file.as_ref().map_or(Ok(None), SideFile::read) {
            Ok(Some(_)) => GuardState::Earlier,
            Ok(None) => GuardState::NoFile,
            Err(error) => {
                tracing::warn!(%error, file = Self::FILE, "Cannot read the file of the last start");
                GuardState::NoFile
            }
        };
        Self { file, state }
    }

    /// Whether an earlier run did not end its change to a saved mode. No saved mode is safe then.
    pub(super) fn blocks(&self, mode: DisplayMode) -> bool {
        let is_blocked = self.state == GuardState::Earlier;
        if is_blocked {
            tracing::warn!(
                %mode,
                "An earlier start did not end the change to a saved video mode, so the window is \
                 borderless. The player can select the mode again"
            );
        }
        is_blocked
    }

    /// Whether the game can go to the saved mode. The disk has the start before this gives
    /// `true`.
    pub(super) fn allows(&mut self, start: &FullscreenStart) -> bool {
        let Some(file) = &self.file else {
            return true;
        };
        if self.blocks(start.mode) {
            return false;
        }
        let written = toml::to_string(start)
            .map_err(io::Error::other)
            .and_then(|text| file.write(&text));
        if let Err(error) = written {
            tracing::warn!(
                %error,
                file = Self::FILE,
                "Cannot write the file that protects the start, so the window is borderless"
            );
            return false;
        }
        self.state = GuardState::Own;
        true
    }

    /// The start of this run ended, and the game still runs.
    pub(super) fn start_ended(&mut self) {
        if self.state == GuardState::Own {
            self.remove();
        }
    }

    /// The player kept an exclusive mode, and the monitor has it.
    pub(super) fn player_kept_mode(&mut self) {
        if self.state == GuardState::Earlier {
            self.remove();
        }
    }

    /// The game ends in a normal way.
    pub(super) fn end(&mut self) {
        if matches!(self.state, GuardState::Own | GuardState::NotDeleted) {
            self.remove();
        }
    }

    fn remove(&mut self) {
        self.state = match self.file.as_ref().map(SideFile::remove) {
            None | Some(Ok(())) => GuardState::NoFile,
            Some(Err(error)) => {
                tracing::warn!(%error, file = Self::FILE, "Cannot remove the file of this start");
                GuardState::NotDeleted
            }
        };
    }
}
