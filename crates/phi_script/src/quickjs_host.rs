use rquickjs::{function::Func, CatchResultExt, CaughtError, Coerced, FromJs, Object, Value};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::commonjs_shim::COMMONJS_SHIM;
use crate::display_calls::DISPLAY_GLOBAL;
use crate::phase_calls::PhaseCalls;
use crate::physics_calls::PHYSICS_GLOBAL;
use crate::protocol::{
    check_version, decode_commands, encode_step, PROTOCOL_GLOBAL, STEP_GLOBAL, TAKE_SAVES_GLOBAL,
};
use crate::ScriptError;

pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
    calls: PhaseCalls,
}

impl QuickJsHost {
    /// Loads a script bundle, and checks its script protocol version.
    pub fn new(bundled_js: &str) -> Result<Self, ScriptError> {
        let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let context =
            rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        let slot = PhaseCalls::default();
        let calls = slot.clone();
        context.with(|ctx| -> Result<(), ScriptError> {
            ctx.globals()
                .set(
                    PHYSICS_GLOBAL,
                    Func::from(move |input: String| calls.call(&input)),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            let reads = slot.clone();
            ctx.globals()
                .set(
                    crate::world_reads::WORLD_GLOBAL,
                    Func::from(move |id: f64| reads.world_transform(id)),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            let locals = slot.clone();
            ctx.globals()
                .set(
                    crate::local_reads::LOCAL_GLOBAL,
                    Func::from(move |id: f64| locals.local_transform(id)),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            let display = slot.clone();
            ctx.globals()
                .set(
                    DISPLAY_GLOBAL,
                    Func::from(move |call: String| display.call_display(&call)),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            ctx.eval::<(), _>(COMMONJS_SHIM)
                .catch(&ctx)
                .map_err(|error| {
                    ScriptError::Runtime(format!("CommonJS shim failed: {}", exception_text(error)))
                })?;
            ctx.eval::<(), _>(bundled_js).catch(&ctx).map_err(|error| {
                ScriptError::Runtime(format!(
                    "script bundle evaluation failed: {}",
                    exception_text(error)
                ))
            })?;
            // Scripts that never load the runtime have no version either, and need this hint more.
            ctx.globals()
                .get::<_, rquickjs::Function>(STEP_GLOBAL)
                .map_err(missing_step_function)?;
            let version: rquickjs::Value = ctx
                .globals()
                .get(PROTOCOL_GLOBAL)
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            check_version(version.as_int().and_then(|v| u32::try_from(v).ok()))
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
            calls: slot,
        })
    }

    pub(crate) fn calls(&self) -> &PhaseCalls {
        &self.calls
    }

    pub fn step(&self, payload: &StepPayload<'_>) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let payload_json = encode_step(payload)?;

        let out_json: String = self.context.with(|ctx| -> Result<String, ScriptError> {
            let step_fn: rquickjs::Function = ctx
                .globals()
                .get(STEP_GLOBAL)
                .map_err(missing_step_function)?;
            step_fn.call((payload_json,)).catch(&ctx).map_err(|error| {
                ScriptError::Runtime(format!("component step error: {}", exception_text(error)))
            })
        })?;

        decode_commands(&out_json)
    }

    /// The commands of a step that failed that Rust also applies, in the order of their calls.
    pub(crate) fn take_saves(&self) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let json = self.context.with(|ctx| -> Result<String, ScriptError> {
            let take: rquickjs::Function = ctx
                .globals()
                .get(TAKE_SAVES_GLOBAL)
                .map_err(|error| ScriptError::Runtime(error.to_string()))?;
            take.call(())
                .catch(&ctx)
                .map_err(|error| ScriptError::Runtime(exception_text(error)))
        })?;
        decode_commands(&json)
    }
}

fn missing_step_function(err: rquickjs::Error) -> ScriptError {
    ScriptError::Runtime(format!(
        "missing {STEP_GLOBAL} runtime bridge (did scripts/index.ts call registerComponents from phi-engine/scene?): {err}"
    ))
}

/// Formats the error name and message as `Error.prototype.toString` does. Reading the stack
/// first and not calling a script-defined formatter keeps the original diagnostic intact.
fn exception_text(error: CaughtError<'_>) -> String {
    let CaughtError::Exception(exception) = &error else {
        return error.to_string();
    };
    let stack = exception.stack();
    let object = exception.as_object();
    let name = error_field(object, "name", "Error");
    let message = error_field(object, "message", "");
    let mut text = if name.is_empty() {
        message
    } else if message.is_empty() {
        name
    } else {
        format!("{name}: {message}")
    };
    if let Some(stack) = stack {
        text.push('\n');
        text.push_str(&stack);
    }
    text
}

fn error_field(object: &Object<'_>, key: &str, default: &str) -> String {
    let Ok(value) = object.get::<_, Value>(key).catch(object.ctx()) else {
        return default.to_owned();
    };
    if value.is_undefined() {
        return default.to_owned();
    }
    Coerced::<String>::from_js(object.ctx(), value)
        .catch(object.ctx())
        .map(|text| text.0)
        .unwrap_or_else(|_| default.to_owned())
}
