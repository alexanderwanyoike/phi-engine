use serde::{Deserialize, Serialize};

use crate::frame_limit::FrameLimit;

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
    pub frame_limit: FrameLimit,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            vsync: true,
            frame_limit: FrameLimit::NONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::DisplaySettings;
    use crate::frame_limit::FrameLimit;

    #[test]
    fn the_default_is_vsync_with_no_frame_limit() {
        let settings = DisplaySettings::default();

        assert!(settings.vsync);
        assert_eq!(settings.frame_limit, FrameLimit::NONE);
    }

    #[test]
    fn a_frame_limit_of_zero_is_no_limit() {
        let settings: DisplaySettings =
            serde_json::from_value(json!({ "vsync": false, "frame_limit": 0 })).unwrap();

        assert!(!settings.vsync);
        assert_eq!(settings.frame_limit, FrameLimit::NONE);
        assert_eq!(serde_json::to_value(settings).unwrap()["frame_limit"], 0);
    }

    #[test]
    fn a_missing_value_keeps_its_default() {
        let settings: DisplaySettings =
            serde_json::from_value(json!({ "frame_limit": 120 })).unwrap();

        assert!(settings.vsync);
        assert_eq!(settings.frame_limit, FrameLimit::try_from(120).unwrap());
    }

    #[test]
    fn an_unknown_setting_is_an_error() {
        let result = serde_json::from_value::<DisplaySettings>(json!({ "vsnyc": false }));

        assert!(result.is_err(), "a wrong name was ignored");
    }
}
