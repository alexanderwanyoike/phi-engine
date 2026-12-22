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
    /// The values after the changes of the patch that wait for a confirm.
    pub(crate) fn with_window_values(&self, patch: &DisplayPatch) -> Self {
        let mut next = self.clone();
        if let Some(mode) = patch.mode {
            next.settings.window_mode = WindowMode::Fullscreen;
            next.fullscreen_mode = Some(mode);
        }
        next
    }
}
