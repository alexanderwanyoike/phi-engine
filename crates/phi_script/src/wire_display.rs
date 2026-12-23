use phi_render::{
    DisplayChange, DisplayControl, DisplayMode, DisplayMonitor, RevertReason, WindowMode,
    WindowSize,
};
use serde::{Deserialize, Serialize};

/// The display for the scripts. All display data has the names of the script API, so that an
/// error about a value has the name that the script wrote.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WireDisplay {
    supports: WireDisplaySupport,
    monitors: Vec<DisplayMonitor>,
    window_monitor: Option<String>,
    modes: Vec<WireDisplayMode>,
    #[serde(flatten)]
    state: WireDisplayState,
}

impl WireDisplay {
    pub(crate) fn new(display: &DisplayControl) -> Self {
        let support = display.support();
        Self {
            supports: WireDisplaySupport {
                window_modes: support.window_modes.clone(),
                modes: support.modes,
                sizes: support.sizes,
                monitors: support.monitors,
                vsync: support.vsync,
                frame_limit: support.frame_limit,
            },
            monitors: display.monitors().to_vec(),
            window_monitor: display.window_monitor().map(str::to_owned),
            modes: display.modes().iter().copied().map(Into::into).collect(),
            state: WireDisplayState::new(display),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct WireDisplaySupport {
    window_modes: Vec<WindowMode>,
    modes: bool,
    sizes: bool,
    monitors: bool,
    vsync: bool,
    frame_limit: bool,
}

/// What a display call can change.
#[derive(Debug, Serialize)]
pub(crate) struct WireDisplayState {
    current: WireDisplayValues,
    change: WireDisplayChange,
}

impl WireDisplayState {
    pub(crate) fn new(display: &DisplayControl) -> Self {
        let values = display.current();
        Self {
            current: WireDisplayValues {
                window_mode: values.settings.window_mode,
                mode: values.fullscreen_mode.map(Into::into),
                size: values.window_size,
                monitor: values.monitor.clone(),
                vsync: values.settings.vsync,
                frame_limit: values.settings.frame_limit.into(),
            },
            change: display.change().into(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct WireDisplayValues {
    window_mode: WindowMode,
    mode: Option<WireDisplayMode>,
    size: Option<WindowSize>,
    monitor: Option<String>,
    vsync: bool,
    frame_limit: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct WireDisplayMode {
    width: u32,
    height: u32,
    refresh_rate: u32,
}

impl From<DisplayMode> for WireDisplayMode {
    fn from(mode: DisplayMode) -> Self {
        Self {
            width: mode.width,
            height: mode.height,
            refresh_rate: mode.refresh_rate,
        }
    }
}

impl From<WireDisplayMode> for DisplayMode {
    fn from(mode: WireDisplayMode) -> Self {
        Self {
            width: mode.width,
            height: mode.height,
            refresh_rate: mode.refresh_rate,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "state",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
enum WireDisplayChange {
    None,
    Waiting { seconds_left: f32 },
    Kept,
    Reverted { reason: WireRevertReason },
}

impl From<DisplayChange> for WireDisplayChange {
    fn from(change: DisplayChange) -> Self {
        match change {
            DisplayChange::None => Self::None,
            DisplayChange::Waiting { seconds_left } => Self::Waiting { seconds_left },
            DisplayChange::Kept => Self::Kept,
            DisplayChange::Reverted { reason } => Self::Reverted {
                reason: reason.into(),
            },
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
enum WireRevertReason {
    Player,
    Timeout,
    Refused,
    WindowLost,
}

impl From<RevertReason> for WireRevertReason {
    fn from(reason: RevertReason) -> Self {
        match reason {
            RevertReason::Player => Self::Player,
            RevertReason::Timeout => Self::Timeout,
            RevertReason::Refused => Self::Refused,
            RevertReason::WindowLost => Self::WindowLost,
        }
    }
}
