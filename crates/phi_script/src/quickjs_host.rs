use rquickjs::CatchResultExt;

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::protocol::{check_version, PROTOCOL_GLOBAL, STEP_GLOBAL};
use crate::ScriptError;

const CJS_SHIM: &str =
    "globalThis.module = { exports: {} }; globalThis.exports = globalThis.module.exports;";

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
            ctx.eval::<(), _>(CJS_SHIM)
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
        let payload_json =
            serde_json::to_string(payload).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        let out_json: String = self.context.with(|ctx| -> Result<String, ScriptError> {
            let step_fn: rquickjs::Function = ctx
                .globals()
                .get(STEP_GLOBAL)
                .map_err(missing_step_function)?;
            step_fn
                .call((payload_json,))
                .catch(&ctx)
                .map_err(|e| ScriptError::Runtime(format!("component step error: {e}")))
        })?;

        serde_json::from_str(&out_json)
            .map_err(|e| ScriptError::Runtime(format!("invalid runtime command payload: {e}")))
    }
}

fn missing_step_function(err: rquickjs::Error) -> ScriptError {
    ScriptError::Runtime(format!(
        "missing {STEP_GLOBAL} runtime bridge (did scripts/index.ts call registerComponents from phi-engine/scene?): {err}"
    ))
}
