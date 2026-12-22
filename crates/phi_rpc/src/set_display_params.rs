use phi_render::{Confirm, DisplayMode, DisplayPatch, FrameLimit, WindowMode, WindowSize};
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
    confirm_seconds: Option<f32>,
    #[serde(default)]
    keep: bool,
}

impl SetDisplayParams {
    pub(crate) fn confirm(&self) -> Result<Confirm, String> {
        let option = match (self.keep, self.confirm_seconds) {
            (true, _) => Some("keep"),
            (false, Some(_)) => Some("confirm_seconds"),
            (false, None) => None,
        };
        if let Some(option) = option.filter(|_| !self.has_value_that_waits()) {
            return Err(format!(
                "{option} needs a window_mode, mode, size or monitor. Call render.confirm_display \
                 (in MCP render_confirm_display) to keep the change that waits"
            ));
        }
        match (self.keep, self.confirm_seconds) {
            (true, Some(_)) => Err(
                "keep skips the wait and confirm_seconds sets its time. Use one of them".to_owned(),
            ),
            (true, None) => Ok(Confirm::NotNeeded),
            (false, Some(seconds)) => Ok(Confirm::Within { seconds }),
            (false, None) => Ok(Confirm::default()),
        }
    }

    fn has_value_that_waits(&self) -> bool {
        self.window_mode.is_some()
            || self.mode.is_some()
            || self.size.is_some()
            || self.monitor.is_some()
    }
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
