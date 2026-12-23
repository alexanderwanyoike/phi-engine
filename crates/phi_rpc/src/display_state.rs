use phi_render::{DisplayControl, DisplayMode, DisplayMonitor, DisplaySupport};
use serde::Serialize;

use crate::display_answer::DisplayAnswer;

/// All that an agent needs to change the display.
#[derive(Serialize)]
pub(crate) struct DisplayState<'a> {
    supports: &'a DisplaySupport,
    monitors: &'a [DisplayMonitor],
    window_monitor: Option<&'a str>,
    modes: &'a [DisplayMode],
    #[serde(flatten)]
    answer: DisplayAnswer<'a>,
}

impl<'a> From<&'a DisplayControl> for DisplayState<'a> {
    fn from(display: &'a DisplayControl) -> Self {
        Self {
            supports: display.support(),
            monitors: display.monitors(),
            window_monitor: display.window_monitor(),
            modes: display.modes(),
            answer: display.into(),
        }
    }
}
