use phi_render::{DisplayMode, DisplayValues, WindowMode, WindowSize};

/// The values of the display control that the window uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AppliedWindow {
    pub(super) window_mode: WindowMode,
    /// Only for fullscreen. `None` is the mode of the desktop.
    pub(super) fullscreen_mode: Option<DisplayMode>,
    /// Only for a window. `None` is the size of `phi.toml`.
    pub(super) window_size: Option<WindowSize>,
    /// `None` is the monitor that the system selected.
    pub(super) monitor: Option<String>,
}

impl From<&DisplayValues> for AppliedWindow {
    fn from(values: &DisplayValues) -> Self {
        let window_mode = values.settings.window_mode;
        Self {
            window_mode,
            fullscreen_mode: values
                .fullscreen_mode
                .filter(|_| window_mode == WindowMode::Fullscreen),
            window_size: values
                .window_size
                .filter(|_| window_mode == WindowMode::Windowed),
            monitor: values.monitor.clone(),
        }
    }
}
