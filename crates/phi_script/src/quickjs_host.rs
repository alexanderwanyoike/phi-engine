use phi_input::ActionState;
use serde::Serialize;

use crate::ScriptError;
use crate::commands::ScriptCmd;

#[derive(Debug, Serialize)]
pub struct FramePayload {
    pub dt: f32,
    pub time: f64,
    pub frame: u64,
    pub input: ActionState,
}

const JS_PRELUDE: &str = r#"
globalThis.module = { exports: {} };
globalThis.exports = globalThis.module.exports;
globalThis.__phiNextHandle = 1;

globalThis.__phiCreateContext = function(frame) {
    const cmds = [];
    return {
        dt: frame.dt,
        time: frame.time,
        frame: frame.frame,
        input: frame.input,
        _cmds: cmds,
        spawn(def) {
            const handle = globalThis.__phiNextHandle++;
            cmds.push({
                op: "spawn",
                handle,
                name: def.name ?? null,
                tag: def.tag ?? null,
                x: def.x ?? 0,
                y: def.y ?? 0,
                z: def.z ?? 0,
                rotation: def.rotation ?? 0,
                scale_x: def.scaleX ?? def.scale ?? 1,
                scale_y: def.scaleY ?? def.scale ?? 1,
                color: def.color ?? [1, 1, 1, 1],
                emissive: def.emissive ?? 1.0,
                shape: def.shape ?? "quad",
            });
            return handle;
        },
        despawn(handle) {
            cmds.push({ op: "despawn", handle });
        },
        setTransform(handle, x, y, rotation, scaleX, scaleY, z) {
            cmds.push({
                op: "set_transform",
                handle,
                x,
                y,
                rotation: rotation ?? null,
                scale_x: scaleX ?? null,
                scale_y: scaleY ?? null,
                z: z ?? null,
            });
        },
        setColor(handle, r, g, b, a, emissive) {
            cmds.push({
                op: "set_color",
                handle,
                color: [r, g, b, a ?? 1.0],
                emissive: emissive ?? null,
            });
        },
        setCamera(x, y, halfHeight) {
            cmds.push({ op: "set_camera", x, y, half_height: halfHeight ?? null });
        },
        setPostProcess(patch) {
            cmds.push({
                op: "set_post_process",
                bloom_intensity: patch.bloomIntensity ?? null,
                saturation: patch.saturation ?? null,
                exposure: patch.exposure ?? null,
            });
        },
        setHud(bars, statusTitle) {
            cmds.push({
                op: "set_hud",
                bars: bars.map(b => ({
                    x: b.x,
                    y: b.y,
                    width: b.width,
                    height: b.height,
                    fill: b.fill,
                    color: b.color,
                    bg_color: b.bgColor ?? [0.05, 0.06, 0.12, 0.78],
                })),
                status_title: statusTitle ?? null,
            });
        },
        playSound(sound) {
            cmds.push({ op: "play_sound", sound });
        },
        log(message) {
            cmds.push({ op: "log", message: String(message) });
        },
    };
};

globalThis.__phiResolveHook = function(name) {
    if (globalThis.module && globalThis.module.exports && typeof globalThis.module.exports[name] === "function") {
        return globalThis.module.exports[name];
    }
    if (typeof globalThis[name] === "function") {
        return globalThis[name];
    }
    return null;
};

globalThis.__phiInvokeInit = function(frameJson) {
    const ctx = globalThis.__phiCreateContext(JSON.parse(frameJson));
    const fn = globalThis.__phiResolveHook("onInit");
    if (fn) fn(ctx);
    return JSON.stringify(ctx._cmds);
};

globalThis.__phiInvokeUpdate = function(frameJson) {
    const ctx = globalThis.__phiCreateContext(JSON.parse(frameJson));
    const fn = globalThis.__phiResolveHook("onUpdate");
    if (fn) fn(ctx);
    return JSON.stringify(ctx._cmds);
};
"#;

#[cfg(not(target_arch = "wasm32"))]
pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
}

#[cfg(not(target_arch = "wasm32"))]
impl QuickJsHost {
    pub fn new(js_source: &str) -> Result<Self, ScriptError> {
        let runtime =
            rquickjs::Runtime::new().map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let context =
            rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        context.with(|ctx| -> Result<(), ScriptError> {
            ctx.eval::<(), _>(JS_PRELUDE)
                .map_err(|e| ScriptError::Runtime(format!("prelude error: {e}")))?;
            ctx.eval::<(), _>(js_source)
                .map_err(|e| ScriptError::Runtime(format!("script load error: {e}")))?;
            Ok(())
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
        })
    }

    pub fn call_hook(
        &self,
        hook_name: &str,
        payload: &FramePayload,
    ) -> Result<Vec<ScriptCmd>, ScriptError> {
        let frame_json =
            serde_json::to_string(payload).map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let cmds_json: String = self.context.with(|ctx| -> Result<String, ScriptError> {
            let func: rquickjs::Function = ctx
                .globals()
                .get(hook_name)
                .map_err(|e| ScriptError::Runtime(format!("missing {hook_name}: {e}")))?;
            func.call((frame_json,))
                .map_err(|e| ScriptError::Runtime(format!("hook {hook_name} failed: {e}")))
        })?;

        serde_json::from_str(&cmds_json)
            .map_err(|e| ScriptError::Runtime(format!("invalid command batch: {e}")))
    }
}
