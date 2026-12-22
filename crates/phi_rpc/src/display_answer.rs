use phi_render::{DisplayChange, DisplayControl, DisplayValues};
use serde::Serialize;

/// The change and the current values of the display, for an agent.
#[derive(Serialize)]
pub(crate) struct DisplayAnswer<'a> {
    #[serde(flatten)]
    change: DisplayChange,
    /// What the agent can do now.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<&'static str>,
    current: &'a DisplayValues,
}

impl<'a> From<&'a DisplayControl> for DisplayAnswer<'a> {
    fn from(display: &'a DisplayControl) -> Self {
        let change = display.change();
        let is_waiting = matches!(change, DisplayChange::Waiting { .. });
        Self {
            change,
            next: is_waiting.then_some(
                "Call render.confirm_display to keep this change, or it goes back. \
                 Use keep: true to skip the wait.",
            ),
            current: display.current(),
        }
    }
}
