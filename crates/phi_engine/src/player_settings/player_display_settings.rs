use phi_render::{DisplaySettings, FrameLimit, WindowMode};
use serde::{Deserialize, Serialize};

/// The `[display]` table of the settings file. A missing value keeps its setting. `phi.toml` has
/// a type of its own, so a game cannot set a value that only the player has, such as a monitor.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlayerDisplaySettings {
    vsync: Option<bool>,
    /// `0` removes the frame limit.
    frame_limit: Option<FrameLimit>,
    window_mode: Option<WindowMode>,
}

impl PlayerDisplaySettings {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn apply(&self, settings: &mut DisplaySettings) {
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

impl From<DisplaySettings> for PlayerDisplaySettings {
    fn from(settings: DisplaySettings) -> Self {
        Self {
            vsync: Some(settings.vsync),
            frame_limit: Some(settings.frame_limit),
            window_mode: Some(settings.window_mode),
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_render::{DisplaySettings, FrameLimit, WindowMode};

    use super::PlayerDisplaySettings;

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

        PlayerDisplaySettings {
            vsync: Some(false),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 60));
    }

    #[test]
    fn a_frame_limit_of_zero_removes_the_limit() {
        let mut settings = limited(true, 60);

        PlayerDisplaySettings {
            frame_limit: Some(FrameLimit::NONE),
            ..PlayerDisplaySettings::default()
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

        PlayerDisplaySettings {
            frame_limit: Some(FrameLimit::try_from(120).unwrap()),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut settings);

        assert_eq!(settings, limited(false, 120));
    }

    #[test]
    fn a_patch_changes_the_window_mode() {
        let mut settings = limited(true, 60);

        PlayerDisplaySettings {
            window_mode: Some(WindowMode::Borderless),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut settings);

        assert_eq!(settings.window_mode, WindowMode::Borderless);
        assert_eq!(settings.frame_limit, FrameLimit::try_from(60).unwrap());
    }
}
