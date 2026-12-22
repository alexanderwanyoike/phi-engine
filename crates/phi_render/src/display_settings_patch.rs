use serde::{Deserialize, Serialize};

use crate::display_settings::DisplaySettings;
use crate::frame_limit::FrameLimit;
use crate::window_mode::WindowMode;

/// A change to some of the `DisplaySettings`. The settings file of the player and
/// `render.set_display` of RPC give one. A missing value keeps its setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisplaySettingsPatch {
    pub vsync: Option<bool>,
    /// `0` removes the frame limit.
    pub frame_limit: Option<FrameLimit>,
    pub window_mode: Option<WindowMode>,
}

impl DisplaySettingsPatch {
    pub fn apply(&self, settings: &mut DisplaySettings) {
        if let Some(vsync) = self.vsync {
            settings.vsync = vsync;
        }
        if let Some(limit) = self.frame_limit {
            settings.frame_limit = limit;
        }
        if let Some(mode) = self.window_mode {
            settings.window_mode = mode;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DisplaySettingsPatch;
    use crate::display_settings::DisplaySettings;
    use crate::frame_limit::FrameLimit;
    use crate::window_mode::WindowMode;

    fn limited(vsync: bool, limit: u32) -> DisplaySettings {
        DisplaySettings {
            vsync,
            frame_limit: FrameLimit::try_from(limit).unwrap(),
            ..DisplaySettings::default()
        }
    }

    #[test]
    fn a_patch_changes_only_its_values() {
        let mut settings = limited(true, 60);

        DisplaySettingsPatch {
            vsync: Some(false),
            ..DisplaySettingsPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 60));
    }

    #[test]
    fn a_frame_limit_of_zero_removes_the_limit() {
        let mut settings = limited(true, 60);

        DisplaySettingsPatch {
            frame_limit: Some(FrameLimit::NONE),
            ..DisplaySettingsPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings.frame_limit, FrameLimit::NONE);
        assert!(settings.vsync);
    }

    #[test]
    fn a_patch_sets_a_new_frame_limit() {
        let mut settings = DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::NONE,
            ..DisplaySettings::default()
        };

        DisplaySettingsPatch {
            frame_limit: Some(FrameLimit::try_from(120).unwrap()),
            ..DisplaySettingsPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 120));
    }

    #[test]
    fn a_patch_changes_the_window_mode() {
        let mut settings = limited(true, 60);

        DisplaySettingsPatch {
            window_mode: Some(WindowMode::Borderless),
            ..DisplaySettingsPatch::default()
        }
        .apply(&mut settings);

        assert_eq!(settings.window_mode, WindowMode::Borderless);
        assert_eq!(settings.frame_limit, FrameLimit::try_from(60).unwrap());
    }
}
