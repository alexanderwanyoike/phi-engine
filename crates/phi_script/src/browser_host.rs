use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::protocol::{check_version, PROTOCOL_GLOBAL, STEP_GLOBAL};
use crate::ScriptError;

/// Runs the scripts in the JavaScript engine of the page, through the step function that
/// their bundle sets. The page loads the bundle with a script tag, so Rust evaluates no code
/// from text.
pub struct BrowserHost {
    step: Function,
}

impl BrowserHost {
    /// Finds the step function of the bundle that the page loaded, and checks the script
    /// protocol version that the bundle set.
    pub fn new() -> Result<Self, ScriptError> {
        let step = global(STEP_GLOBAL)?.dyn_into::<Function>().map_err(|_| {
            ScriptError::Runtime(format!(
                "missing {STEP_GLOBAL} runtime bridge (the page must load the script bundle before the game starts)"
            ))
        })?;
        let version = global(PROTOCOL_GLOBAL)?.as_f64();
        check_version(version.and_then(protocol_number))?;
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
            ScriptError::Runtime(format!("{STEP_GLOBAL} did not give the commands as text"))
        })?;

        serde_json::from_str(&out_json)
            .map_err(|e| ScriptError::Runtime(format!("invalid runtime command payload: {e}")))
    }
}

fn global(name: &str) -> Result<JsValue, ScriptError> {
    Reflect::get(&js_sys::global(), &JsValue::from_str(name))
        .map_err(|error| ScriptError::Runtime(exception_message(&error)))
}

/// A JavaScript number that is a whole `u32`, as a version must be.
fn protocol_number(value: f64) -> Option<u32> {
    let whole = value.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&value);
    // The check above makes the cast exact.
    whole.then_some(value as u32)
}

/// The text of a thrown value. For an `Error`, it is the name and the message.
fn exception_message(value: &JsValue) -> String {
    match value.dyn_ref::<js_sys::Error>() {
        Some(error) => String::from(error.to_string()),
        None => value.as_string().unwrap_or_else(|| format!("{value:?}")),
    }
}
