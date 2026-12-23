//! The display calls of a step. A script gets an error at the call, and reads the new state in
//! the same step. The calls change a copy, because the commands of a step change the world at
//! its end, in their order with the saves of the settings.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::apply_display::ApplyDisplayCommand;
use crate::display_call_error::DisplayCallError;
use crate::phase_calls::PhaseCalls;
use crate::wire_display::WireDisplayState;

pub(crate) const DISPLAY_GLOBAL: &str = "__phiDisplay";

#[derive(Deserialize)]
#[serde(tag = "op")]
enum DisplayCall {
    #[serde(rename = "apply_display")]
    Apply(ApplyDisplayCommand),
    #[serde(rename = "confirm_display")]
    Confirm,
    #[serde(rename = "revert_display")]
    Revert,
}

/// The answer for `callDisplay.ts`.
#[derive(Serialize)]
enum Answer {
    Ok(WireDisplayState),
    Err(DisplayCallError),
}

impl PhaseCalls {
    /// Runs a display call on the copy of this step, and gives the new state or the error.
    pub(crate) fn call_display(&self, call: &str) -> String {
        let answer = match self.run_display_call(call) {
            Ok(state) => Answer::Ok(state),
            Err(error) => Answer::Err(error),
        };
        serde_json::to_string(&answer).expect("a display answer contains only JSON values")
    }

    fn run_display_call(&self, call: &str) -> Result<WireDisplayState, DisplayCallError> {
        let mut slot = self.0.borrow_mut();
        let context = slot.as_mut().ok_or_else(DisplayCallError::no_step)?;
        // An error from a JSON value has no position in the text, which means nothing to a script.
        let call: DisplayCall = serde_json::from_str::<Value>(call)
            .and_then(serde_json::from_value)
            .map_err(|error| DisplayCallError::unreadable(&error))?;
        let display = &mut context.display;
        match call {
            DisplayCall::Apply(command) => command.run(display)?,
            DisplayCall::Confirm => display.confirm(),
            DisplayCall::Revert => display.revert(),
        }
        Ok(WireDisplayState::new(display))
    }
}
