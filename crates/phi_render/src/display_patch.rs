use crate::display_mode::DisplayMode;

/// A change to some of the display values. A missing value keeps its value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayPatch {
    /// An item of `DisplayControl::modes`. It goes to exclusive fullscreen.
    pub mode: Option<DisplayMode>,
}
