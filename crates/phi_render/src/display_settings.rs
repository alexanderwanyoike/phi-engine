use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::window_mode::WindowMode;

/// How the desktop window shows the frames of the game.
///
/// The settings come from `[display]` in `phi.toml`, then from the settings file of the player,
/// and can change while the game runs (`render.set_display` of RPC). A browser page ignores
/// them, because the browser gives each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DisplaySettings {
    /// When true, each frame waits for a refresh of the display.
    pub vsync: bool,
    /// The largest number of frames in each second. In a file, `0` means no limit.
    #[serde(with = "frame_limit_number")]
    pub frame_limit: Option<NonZeroU32>,
    pub window_mode: WindowMode,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            vsync: true,
            frame_limit: None,
            window_mode: WindowMode::Windowed,
        }
    }
}

/// A TOML file has no null value, so `0` is no limit in files and in RPC.
mod frame_limit_number {
    use std::num::NonZeroU32;

    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(
        limit: &Option<NonZeroU32>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(limit.map_or(0, NonZeroU32::get))
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NonZeroU32>, D::Error> {
        u32::deserialize(deserializer).map(NonZeroU32::new)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use serde_json::json;

    use super::DisplaySettings;
    use crate::window_mode::WindowMode;

    #[test]
    fn the_default_is_vsync_with_no_frame_limit() {
        let settings = DisplaySettings::default();

        assert!(settings.vsync);
        assert_eq!(settings.frame_limit, None);
    }

    #[test]
    fn the_default_window_mode_is_a_window() {
        assert_eq!(DisplaySettings::default().window_mode, WindowMode::Windowed);
    }

    #[test]
    fn the_window_modes_have_lower_case_names() {
        for (name, mode) in [
            ("windowed", WindowMode::Windowed),
            ("borderless", WindowMode::Borderless),
            ("fullscreen", WindowMode::Fullscreen),
        ] {
            let settings: DisplaySettings =
                serde_json::from_value(json!({ "window_mode": name })).unwrap();

            assert_eq!(settings.window_mode, mode);
        }
    }

    #[test]
    fn an_unknown_window_mode_is_an_error() {
        let result =
            serde_json::from_value::<DisplaySettings>(json!({ "window_mode": "maximized" }));

        assert!(result.is_err(), "a wrong window mode was ignored");
    }

    #[test]
    fn a_frame_limit_of_zero_is_no_limit() {
        let settings: DisplaySettings =
            serde_json::from_value(json!({ "vsync": false, "frame_limit": 0 })).unwrap();

        assert!(!settings.vsync);
        assert_eq!(settings.frame_limit, None);
        assert_eq!(serde_json::to_value(settings).unwrap()["frame_limit"], 0);
    }

    #[test]
    fn a_missing_value_keeps_its_default() {
        let settings: DisplaySettings =
            serde_json::from_value(json!({ "frame_limit": 120 })).unwrap();

        assert!(settings.vsync);
        assert_eq!(settings.frame_limit, NonZeroU32::new(120));
    }

    #[test]
    fn an_unknown_setting_is_an_error() {
        let result = serde_json::from_value::<DisplaySettings>(json!({ "vsnyc": false }));

        assert!(result.is_err(), "a wrong name was ignored");
    }
}
