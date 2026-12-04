use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::display_settings::DisplaySettings;
use crate::window_mode::WindowMode;

/// A change to some of the `DisplaySettings`. The settings file of the player and
/// `render.set_display` of RPC give one. A missing value keeps its setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplayPatch {
    pub vsync: Option<bool>,
    /// `0` removes the frame limit.
    pub frame_limit: Option<u32>,
    pub window_mode: Option<WindowMode>,
}

impl DisplayPatch {
    pub fn apply(&self, settings: &mut DisplaySettings) {
        if let Some(vsync) = self.vsync {
            settings.vsync = vsync;
        }
        if let Some(limit) = self.frame_limit {
            settings.frame_limit = NonZeroU32::new(limit);
        }
        if let Some(mode) = self.window_mode {
            settings.window_mode = mode;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::DisplayPatch;
    use crate::display_settings::DisplaySettings;
    use crate::window_mode::WindowMode;

    fn limited(vsync: bool, limit: u32) -> DisplaySettings {
        DisplaySettings {
            vsync,
            frame_limit: NonZeroU32::new(limit),
            ..DisplaySettings::default()
        }
    }

    #[test]
    fn a_patch_changes_only_its_values() {
        let mut settings = limited(true, 60);

        DisplayPatch {
            vsync: Some(false),
            ..DisplayPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 60));
    }

    #[test]
    fn a_frame_limit_of_zero_removes_the_limit() {
        let mut settings = limited(true, 60);

        DisplayPatch {
            frame_limit: Some(0),
            ..DisplayPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings.frame_limit, None);
        assert!(settings.vsync);
    }

    #[test]
    fn a_patch_sets_a_new_frame_limit() {
        let mut settings = DisplaySettings {
            vsync: false,
            frame_limit: None,
            ..DisplaySettings::default()
        };

        DisplayPatch {
            frame_limit: Some(120),
            ..DisplayPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 120));
    }

    #[test]
    fn a_patch_changes_the_window_mode() {
        let mut settings = limited(true, 60);

        DisplayPatch {
            window_mode: Some(WindowMode::Borderless),
            ..DisplayPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings.window_mode, WindowMode::Borderless);
        assert_eq!(settings.frame_limit, NonZeroU32::new(60));
    }
}
