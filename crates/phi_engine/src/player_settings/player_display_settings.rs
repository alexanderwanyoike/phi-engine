use phi_render::{DisplayError, DisplayMode, DisplayValues, FrameLimit, WindowMode, WindowSize};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

/// The `[display]` table of the settings file. A missing value keeps its setting. `phi.toml` has
/// a type of its own, so a game cannot set a value that only the player has, such as a monitor.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct PlayerDisplaySettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    vsync: Option<bool>,
    /// `0` removes the frame limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    frame_limit: Option<FrameLimit>,
    window_mode: Option<WindowMode>,
    /// The id of a monitor. It is not a name for the player.
    #[serde(skip_serializing_if = "Option::is_none")]
    monitor: Option<String>,
    #[serde(
        deserialize_with = "window_size",
        skip_serializing_if = "Option::is_none"
    )]
    window_size: Option<WindowSize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fullscreen_mode: Option<DisplayMode>,
}

impl PlayerDisplaySettings {
    /// The only value that a page can change.
    pub(super) fn for_page(self) -> Self {
        Self {
            window_mode: self.window_mode,
            ..Self::default()
        }
    }

    pub(super) fn apply(&self, values: &mut DisplayValues) {
        let settings = &mut values.settings;
        if let Some(vsync) = self.vsync {
            settings.vsync = vsync;
        }
        if let Some(limit) = self.frame_limit {
            settings.frame_limit = limit;
        }
        if let Some(mode) = self.window_mode {
            settings.window_mode = mode;
        }
        values.monitor = self.monitor.clone().or(values.monitor.take());
        values.window_size = self.window_size.or(values.window_size);
        values.fullscreen_mode = self.fullscreen_mode.or(values.fullscreen_mode);
    }
}

/// A size that no window can have must not stop the start.
fn window_size<'de, D: Deserializer<'de>>(size: D) -> Result<Option<WindowSize>, D::Error> {
    let size = WindowSize::deserialize(size)?;
    if !size.is_possible() {
        return Err(D::Error::custom(DisplayError::Size));
    }
    Ok(Some(size))
}

impl From<DisplayValues> for PlayerDisplaySettings {
    fn from(values: DisplayValues) -> Self {
        let settings = values.settings;
        Self {
            vsync: Some(settings.vsync),
            frame_limit: Some(settings.frame_limit),
            window_mode: Some(settings.window_mode),
            monitor: values.monitor,
            window_size: values.window_size,
            fullscreen_mode: values.fullscreen_mode,
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_render::{DisplaySettings, DisplayValues, FrameLimit, WindowMode};

    use super::PlayerDisplaySettings;

    fn limited(vsync: bool, limit: u32) -> DisplayValues {
        DisplayValues::from(DisplaySettings {
            vsync,
            frame_limit: FrameLimit::try_from(limit).unwrap(),
            ..DisplaySettings::default()
        })
    }

    #[test]
    fn a_patch_changes_only_its_values() {
        let mut values = limited(true, 60);

        PlayerDisplaySettings {
            vsync: Some(false),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut values);

        assert_eq!(values, limited(false, 60));
    }

    #[test]
    fn a_frame_limit_of_zero_removes_the_limit() {
        let mut values = limited(true, 60);

        PlayerDisplaySettings {
            frame_limit: Some(FrameLimit::NONE),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut values);

        assert_eq!(values.settings.frame_limit, FrameLimit::NONE);
        assert!(values.settings.vsync);
    }

    #[test]
    fn a_patch_sets_a_new_frame_limit() {
        let mut values = DisplayValues::from(DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::NONE,
            ..DisplaySettings::default()
        });

        PlayerDisplaySettings {
            frame_limit: Some(FrameLimit::try_from(120).unwrap()),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut values);

        assert_eq!(values, limited(false, 120));
    }

    #[test]
    fn a_patch_changes_the_window_mode() {
        let mut values = limited(true, 60);

        PlayerDisplaySettings {
            window_mode: Some(WindowMode::Borderless),
            ..PlayerDisplaySettings::default()
        }
        .apply(&mut values);

        assert_eq!(values.settings.window_mode, WindowMode::Borderless);
        assert_eq!(
            values.settings.frame_limit,
            FrameLimit::try_from(60).unwrap()
        );
    }
}
