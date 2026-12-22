use crate::display_mode::DisplayMode;
use crate::frame_limit::FrameLimit;
use crate::window_mode::WindowMode;

/// A change to some of the display values. A missing value keeps its value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayPatch {
    pub window_mode: Option<WindowMode>,
    /// An item of `DisplayControl::modes`. It goes to exclusive fullscreen.
    pub mode: Option<DisplayMode>,
    pub vsync: Option<bool>,
    /// `0` removes the frame limit.
    pub frame_limit: Option<FrameLimit>,
}

impl DisplayPatch {
    /// True if the patch has a value that can give a black screen, so that it needs a confirm.
    pub(crate) fn has_window_values(&self) -> bool {
        self.window_mode.is_some() || self.mode.is_some()
    }
}
