use js_sys::{Function, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::display_calls::DISPLAY_GLOBAL;
use crate::local_reads::LOCAL_GLOBAL;
use crate::phase_calls::PhaseCalls;
use crate::physics_calls::PHYSICS_GLOBAL;
use crate::protocol::{
    check_version, decode_commands, encode_step, PROTOCOL_GLOBAL, STEP_GLOBAL, TAKE_SAVES_GLOBAL,
};
use crate::world_reads::WORLD_GLOBAL;
use crate::ScriptError;

/// Runs the scripts in the JavaScript engine of the page, through the step function that
/// their bundle sets. The page loads the bundle with a script tag, so Rust evaluates no code
/// from text.
pub struct BrowserHost {
    step: Function,
    calls: PhaseCalls,
    _world_function: Closure<dyn Fn(f64) -> String>,
    _local_function: Closure<dyn Fn(f64) -> String>,
    _physics_function: Closure<dyn Fn(String) -> String>,
    _display_function: Closure<dyn Fn(String) -> String>,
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
        let slot = PhaseCalls::default();
        let calls = slot.clone();
        let function =
            Closure::<dyn Fn(String) -> String>::new(move |input: String| calls.call(&input));
        let reads = slot.clone();
        let world_function =
            Closure::<dyn Fn(f64) -> String>::new(move |id: f64| reads.world_transform(id));
        let locals = slot.clone();
        let local_function =
            Closure::<dyn Fn(f64) -> String>::new(move |id: f64| locals.local_transform(id));
        let display = slot.clone();
        let display_function = Closure::<dyn Fn(String) -> String>::new(move |call: String| {
            display.call_display(&call)
        });
        install(PHYSICS_GLOBAL, function.as_ref())?;
        install(WORLD_GLOBAL, world_function.as_ref())?;
        install(LOCAL_GLOBAL, local_function.as_ref())?;
        install(DISPLAY_GLOBAL, display_function.as_ref())?;
        Ok(Self {
            step,
            calls: slot,
            _world_function: world_function,
            _local_function: local_function,
            _physics_function: function,
            _display_function: display_function,
        })
    }

    pub(crate) fn calls(&self) -> &PhaseCalls {
        &self.calls
    }

    pub fn step(&self, payload: &StepPayload<'_>) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let payload_json = encode_step(payload)?;

        let out = self
            .step
            .call1(&JsValue::UNDEFINED, &JsValue::from_str(&payload_json))
            .map_err(|error| {
                ScriptError::Runtime(format!(
                    "component step error: {}",
                    exception_message(&error)
                ))
            })?;
        decode_commands(&command_text(STEP_GLOBAL, &out)?)
    }

    /// The commands of a step that failed that Rust also applies, in the order of their calls.
    pub(crate) fn take_saves(&self) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let saves = global(TAKE_SAVES_GLOBAL)?
            .dyn_into::<Function>()
            .and_then(|take| take.call0(&JsValue::UNDEFINED))
            .map_err(|error| ScriptError::Runtime(exception_message(&error)))?;
        decode_commands(&command_text(TAKE_SAVES_GLOBAL, &saves)?)
    }
}

fn command_text(function: &str, commands: &JsValue) -> Result<String, ScriptError> {
    commands.as_string().ok_or_else(|| {
        ScriptError::Runtime(format!("{function} did not give the commands as text"))
    })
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

fn install(name: &str, function: &JsValue) -> Result<(), ScriptError> {
    let installed = Reflect::set(&js_sys::global(), &JsValue::from_str(name), function)
        .map_err(|error| ScriptError::Runtime(exception_message(&error)))?;
    if !installed {
        return Err(ScriptError::Runtime(format!("could not install {name}")));
    }
    Ok(())
}
