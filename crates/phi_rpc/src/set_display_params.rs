use phi_render::{DisplayMode, DisplayPatch, FrameLimit, WindowMode, WindowSize};
use serde::Deserialize;

/// The parameters of `render.set_display`. A missing value keeps its value.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetDisplayParams {
    window_mode: Option<WindowMode>,
    mode: Option<DisplayMode>,
    size: Option<WindowSize>,
    monitor: Option<String>,
    vsync: Option<bool>,
    frame_limit: Option<FrameLimit>,
}

impl From<SetDisplayParams> for DisplayPatch {
    fn from(params: SetDisplayParams) -> Self {
        Self {
            window_mode: params.window_mode,
            mode: params.mode,
            size: params.size,
            monitor: params.monitor,
            vsync: params.vsync,
            frame_limit: params.frame_limit,
        }
    }
}
