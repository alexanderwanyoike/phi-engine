use serde::Serialize;

use crate::display_mode::DisplayMode;
use crate::display_patch::DisplayPatch;
use crate::display_settings::DisplaySettings;
use crate::window_mode::WindowMode;
use crate::window_size::WindowSize;

/// The display values of the game. `phi.toml` gives only the `settings`, because a game cannot
/// know the monitor of a player.
///
/// The window size and the fullscreen mode are two values, so a player who leaves fullscreen
/// gets the old window size, and a player who enters it gets the old mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DisplayValues {
    #[serde(flatten)]
    pub settings: DisplaySettings,
    /// `None` is the size of `[window]` in `phi.toml`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_size: Option<WindowSize>,
    /// `None` is the current mode of the monitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fullscreen_mode: Option<DisplayMode>,
    /// The id of a monitor. `None` is the monitor that the system selected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monitor: Option<String>,
}

impl From<DisplaySettings> for DisplayValues {
    /// The values of a player who selected no size, no mode and no monitor.
    fn from(settings: DisplaySettings) -> Self {
        Self {
            settings,
            window_size: None,
            fullscreen_mode: None,
            monitor: None,
        }
    }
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

    /// The values after the changes of the patch that wait for a confirm. `window_monitor` is
    /// the id of the monitor that the window is on, if it is known.
    pub(crate) fn with_window_values(
        &self,
        patch: &DisplayPatch,
        window_monitor: Option<&str>,
    ) -> Self {
        let mut next = self.clone();
        if let Some(window_mode) = patch.window_mode {
            next.settings.window_mode = window_mode;
        }
        if let Some(mode) = patch.mode {
            next.settings.window_mode = WindowMode::Fullscreen;
            next.fullscreen_mode = Some(mode);
        }
        if let Some(size) = patch.size {
            next.settings.window_mode = WindowMode::Windowed;
            next.window_size = Some(size);
        }
        if patch.monitor.is_some() && patch.monitor.as_deref() != window_monitor {
            next.monitor.clone_from(&patch.monitor);
            // The new monitor can have no mode of the old one.
            if patch.mode.is_none() && next.settings.window_mode == WindowMode::Fullscreen {
                next.fullscreen_mode = None;
            }
        }
        next
    }
}
