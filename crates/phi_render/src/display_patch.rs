use crate::display_mode::DisplayMode;
use crate::display_settings_patch::DisplaySettingsPatch;
use crate::frame_limit::FrameLimit;
use crate::window_mode::WindowMode;
use crate::window_size::WindowSize;

/// A change to some of the display values. A missing value keeps its value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayPatch {
    pub window_mode: Option<WindowMode>,
    /// An item of `DisplayControl::modes`. It goes to exclusive fullscreen.
    pub mode: Option<DisplayMode>,
    /// It goes to a window of this size.
    pub size: Option<WindowSize>,
    /// The id of an item of `DisplayControl::monitors`.
    pub monitor: Option<String>,
    pub vsync: Option<bool>,
    /// `0` removes the frame limit.
    pub frame_limit: Option<FrameLimit>,
}

impl DisplayPatch {
    /// True if the patch has a value that can give a black screen, so that it needs a confirm.
    pub(crate) fn has_window_values(&self) -> bool {
        self.window_mode.is_some()
            || self.mode.is_some()
            || self.size.is_some()
            || self.monitor.is_some()
    }
}

impl From<DisplaySettingsPatch> for DisplayPatch {
    fn from(patch: DisplaySettingsPatch) -> Self {
        Self {
            window_mode: patch.window_mode,
            vsync: patch.vsync,
            frame_limit: patch.frame_limit,
            ..Self::default()
        }
    }
}
