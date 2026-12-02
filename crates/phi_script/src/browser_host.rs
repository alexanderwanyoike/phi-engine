use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::ScriptError;

const STEP_FUNCTION: &str = "__phiStep";

/// Runs the scripts in the JavaScript engine of the page, through the step function that
/// their bundle sets. The page loads the bundle with a script tag, so Rust evaluates no code
/// from text.
pub struct BrowserHost {
    step: Function,
}

impl BrowserHost {
    pub fn new() -> Result<Self, ScriptError> {
        let value = Reflect::get(&js_sys::global(), &JsValue::from_str(STEP_FUNCTION))
            .map_err(|error| ScriptError::Runtime(exception_message(&error)))?;
        let step = value.dyn_into::<Function>().map_err(|_| {
            ScriptError::Runtime(format!(
                "missing {STEP_FUNCTION} runtime bridge (the page must load the script bundle before the game starts)"
            ))
        })?;
        Ok(Self { step })
    }

    pub fn step(&self, payload: &StepPayload<'_>) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let payload_json =
            serde_json::to_string(payload).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        let out = self
            .step
            .call1(&JsValue::UNDEFINED, &JsValue::from_str(&payload_json))
            .map_err(|error| {
                ScriptError::Runtime(format!(
                    "component step error: {}",
                    exception_message(&error)
                ))
            })?;
        let out_json = out.as_string().ok_or_else(|| {
            ScriptError::Runtime(format!("{STEP_FUNCTION} did not give the commands as text"))
        })?;

        serde_json::from_str(&out_json)
            .map_err(|e| ScriptError::Runtime(format!("invalid runtime command payload: {e}")))
    }
}

/// The text of a thrown value. For an `Error`, it is the name and the message.
fn exception_message(value: &JsValue) -> String {
    match value.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.to_string()),
        None => value.as_string().unwrap_or_else(|| format!("{value:?}")),
    }
}
