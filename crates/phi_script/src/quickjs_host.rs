use rquickjs::CatchResultExt;

use crate::bridge::StepPayload;
use crate::protocol::{PROTOCOL_GLOBAL, SCRIPT_PROTOCOL_VERSION};
use crate::ScriptError;

const CJS_SHIM: &str =
    "globalThis.module = { exports: {} }; globalThis.exports = globalThis.module.exports;";

pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
}

impl QuickJsHost {
    /// Loads a script bundle. A bundle with another script protocol gives an error before its
    /// first step, because its step can fail on the step data of this protocol.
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
            let version: rquickjs::Value = ctx
                .globals()
                .get(PROTOCOL_GLOBAL)
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            let found = version.as_int().and_then(|v| u32::try_from(v).ok());
            if found != Some(SCRIPT_PROTOCOL_VERSION) {
                return Err(ScriptError::ProtocolMismatch { found });
            }
            Ok(())
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
        })
    }

    /// Runs one step of the runtime and gives its commands as JSON text.
    pub fn step(&self, payload: &StepPayload<'_>) -> Result<String, ScriptError> {
        let payload_json =
            serde_json::to_string(payload).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        self.context.with(|ctx| -> Result<String, ScriptError> {
            let step_fn: rquickjs::Function = ctx.globals().get("__phiStep").map_err(|e| {
                ScriptError::Runtime(format!(
                    "missing __phiStep runtime bridge (did scripts/index.ts call registerComponents from phi-engine/scene?): {e}"
                ))
            })?;
            step_fn
                .call((payload_json,))
                .catch(&ctx)
                .map_err(|e| ScriptError::Runtime(format!("component step error: {e}")))
        })
    }
}
