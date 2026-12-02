#[cfg(not(target_arch = "wasm32"))]
use rquickjs::CatchResultExt;

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::ScriptError;

const CJS_SHIM: &str =
    "globalThis.module = { exports: {} }; globalThis.exports = globalThis.module.exports;";

#[cfg(not(target_arch = "wasm32"))]
pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
}

#[cfg(not(target_arch = "wasm32"))]
impl QuickJsHost {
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
            Ok(())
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
            let step_fn: rquickjs::Function = ctx.globals().get("__phiStep").map_err(|e| {
                ScriptError::Runtime(format!(
                    "missing __phiStep runtime bridge (did scripts/index.ts import sdk and call registerComponents?): {e}"
                ))
            })?;
            step_fn
                .call((payload_json,))
                .catch(&ctx)
                .map_err(|e| ScriptError::Runtime(format!("component step error: {e}")))
        })?;

        serde_json::from_str(&out_json)
            .map_err(|e| ScriptError::Runtime(format!("invalid runtime command payload: {e}")))
    }
}
