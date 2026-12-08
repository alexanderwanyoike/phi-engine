use rquickjs::{function::This, CatchResultExt, CaughtError, Function};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::commonjs_shim::COMMONJS_SHIM;
use crate::protocol::{check_version, decode_commands, encode_step, PROTOCOL_GLOBAL, STEP_GLOBAL};
use crate::ScriptError;

pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
}

impl QuickJsHost {
    /// Loads a script bundle, and checks its script protocol version.
    pub fn new(bundled_js: &str) -> Result<Self, ScriptError> {
        let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let context =
            rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        context.with(|ctx| -> Result<(), ScriptError> {
            ctx.eval::<(), _>(COMMONJS_SHIM)
                .map_err(|e| ScriptError::Runtime(format!("CommonJS shim failed: {e}")))?;
            ctx.eval::<(), _>(bundled_js).map_err(|e| {
                ScriptError::Runtime(format!("script bundle evaluation failed: {e}"))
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
        })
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
}

fn missing_step_function(err: rquickjs::Error) -> ScriptError {
    ScriptError::Runtime(format!(
        "missing {STEP_GLOBAL} runtime bridge (did scripts/index.ts call registerComponents from phi-engine/scene?): {err}"
    ))
}

/// Uses JavaScript's error text, like the browser host, and keeps the QuickJS stack.
fn exception_text(error: CaughtError<'_>) -> String {
    let CaughtError::Exception(exception) = &error else {
        return error.to_string();
    };
    let object = exception.as_object();
    let text: Result<String, _> = object
        .get::<_, Function>("toString")
        .and_then(|method| method.call((This(object.clone()),)))
        .catch(object.ctx());
    let Ok(mut text) = text else {
        return error.to_string();
    };
    if let Some(stack) = exception.stack() {
        text.push('\n');
        text.push_str(&stack);
    }
    text
}
