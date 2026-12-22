use std::io;

use phi_storage::SideFile;

use super::fullscreen_start::FullscreenStart;

/// Finds a saved video mode that ended the game at the last start, so that the game does not end
/// at each start. docs/RENDERING.md (A saved mode that ends the game) gives the rules.
#[derive(Debug, Default)]
pub(crate) struct StartGuard {
    file: Option<SideFile>,
    /// The start in the file. `None` if there is no file.
    on_disk: Option<FullscreenStart>,
    /// This run wrote the file.
    is_own: bool,
}

impl StartGuard {
    pub(crate) const FILE: &'static str = "fullscreen-start.toml";

    /// A store with no files has no saved mode from an earlier run, and gives `None`.
    pub(crate) fn new(file: Option<SideFile>) -> Self {
        let text = file.as_ref().and_then(|file| match file.read() {
            Ok(text) => text,
            Err(error) => {
                tracing::warn!(%error, file = Self::FILE, "Cannot read the file of the last start");
                None
            }
        });
        Self {
            // The next saved mode replaces a file that is not correct.
            on_disk: text.and_then(|text| toml::from_str(&text).ok()),
            file,
            is_own: false,
        }
    }

    /// Whether the game can go to the saved mode. The disk has the start before this gives
    /// `true`.
    pub(super) fn allows(&mut self, start: &FullscreenStart) -> bool {
        let Some(file) = &self.file else {
            return true;
        };
        if self.on_disk.as_ref() == Some(start) {
            tracing::warn!(
                mode = %start.mode,
                monitor = start.monitor,
                "The last start did not end the change to the saved video mode, so the window is \
                 borderless. The player can select the mode again"
            );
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
        self.on_disk = Some(start.clone());
        self.is_own = true;
        true
    }

    /// The monitor has the exclusive mode that the player kept, so the next start can use it.
    pub(super) fn mode_works(&mut self) {
        if self.on_disk.is_some() {
            self.remove();
        }
    }

    /// Removes the file of this run, because the game ends in a normal way.
    pub(super) fn end(&mut self) {
        if self.is_own {
            self.remove();
        }
    }

    fn remove(&mut self) {
        self.on_disk = None;
        self.is_own = false;
        if let Some(Err(error)) = self.file.as_ref().map(SideFile::remove) {
            tracing::warn!(%error, file = Self::FILE, "Cannot remove the file of this start");
        }
    }
}
