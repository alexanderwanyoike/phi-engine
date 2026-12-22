use crate::display_mode::DisplayMode;
use crate::display_patch::DisplayPatch;
use crate::display_settings::DisplaySettings;
use crate::window_mode::WindowMode;

/// The display values of the game. `phi.toml` gives only the `settings`, because a game cannot
/// know the monitor of a player.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayValues {
    pub settings: DisplaySettings,
    /// `None` is the current mode of the monitor.
    pub fullscreen_mode: Option<DisplayMode>,
}

impl DisplayValues {
    /// Changes the values that apply with no confirm.
    pub(crate) fn apply_frame_values(&mut self, patch: &DisplayPatch) {
        if let Some(vsync) = patch.vsync {
            self.settings.vsync = vsync;
        }
        if let Some(limit) = patch.frame_limit {
            self.settings.frame_limit = limit;
        }
    }

    /// The values after the changes of the patch that wait for a confirm.
    pub(crate) fn with_window_values(&self, patch: &DisplayPatch) -> Self {
        let mut next = self.clone();
        if let Some(window_mode) = patch.window_mode {
            next.settings.window_mode = window_mode;
        }
        if let Some(mode) = patch.mode {
            next.settings.window_mode = WindowMode::Fullscreen;
            next.fullscreen_mode = Some(mode);
        }
        next
    }
}
