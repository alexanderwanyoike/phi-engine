use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rquickjs::{function::Func, CatchResultExt, CaughtError, Coerced, FromJs, Object, Value};

use crate::bridge::{RuntimeCommand, StepPayload, WireEntity};
use crate::commonjs_shim::COMMONJS_SHIM;
use crate::physics_calls::{PhysicsCallSlot, PHYSICS_GLOBAL};
use crate::protocol::{check_version, decode_commands, encode_step, PROTOCOL_GLOBAL, STEP_GLOBAL};
use crate::script_phase::ScriptPhase;
use crate::wire_transforms::{TransformUpdate, WireTransforms};
use crate::ScriptError;

type WorldSnapshots = Rc<RefCell<HashMap<i64, WireTransforms>>>;

pub struct QuickJsHost {
    _runtime: rquickjs::Runtime,
    context: rquickjs::Context,
    physics: PhysicsCallSlot,
    snapshots: Option<WorldSnapshots>,
}

impl QuickJsHost {
    /// Loads a script bundle, and checks its script protocol version.
    pub fn new(bundled_js: &str) -> Result<Self, ScriptError> {
        let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let context =
            rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        let physics = PhysicsCallSlot::default();
        let calls = physics.clone();
        let snapshots = context.with(|ctx| -> Result<_, ScriptError> {
            ctx.globals()
                .set(
                    PHYSICS_GLOBAL,
                    Func::from(move |input: String| calls.call(&input)),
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
            check_version(version.as_int().and_then(|v| u32::try_from(v).ok()))?;
            let lazy: Value = ctx
                .globals()
                .get("__phiLazyWorldTransforms")
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            if lazy.as_bool() != Some(true) {
                return Ok(None);
            }
            let snapshots = WorldSnapshots::default();
            let reads = snapshots.clone();
            ctx.globals()
                .set(
                    "__phiReadWorld",
                    Func::from(move |id: i64| {
                        let snapshot = reads.borrow().get(&id).copied().unwrap_or_default();
                        serde_json::to_string(&snapshot).map_err(|e| {
                            rquickjs::Error::new_into_js_message(
                                "WireTransforms",
                                "JSON",
                                e.to_string(),
                            )
                        })
                    }),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            Ok(Some(snapshots))
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
            physics,
            snapshots,
        })
    }

    pub(crate) fn physics(&self) -> &PhysicsCallSlot {
        &self.physics
    }

    pub(crate) fn defer_world_transforms(
        &self,
        phase: ScriptPhase,
        entities: &mut [WireEntity<'_>],
        updates: &mut [TransformUpdate],
    ) {
        let Some(snapshots) = &self.snapshots else {
            return;
        };
        let mut snapshots = snapshots.borrow_mut();
        for entity in entities {
            if entity.parent.is_some() {
                snapshots.insert(
                    entity.id,
                    WireTransforms {
                        transform2d: entity.world_transform2d.take(),
                        transform3d: entity.world_transform3d.take(),
                    },
                );
            } else {
                snapshots.remove(&entity.id);
            }
        }
        // EndScene adds new entities but destroys existing ones with their last script snapshot.
        if phase == ScriptPhase::EndScene {
            return;
        }
        for update in updates {
            if update.use_local.is_some() {
                snapshots.remove(&update.id);
            } else {
                snapshots.insert(update.id, std::mem::take(&mut update.transforms));
            }
        }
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

        let commands = decode_commands(&out_json)?;
        if let Some(snapshots) = &self.snapshots {
            let mut snapshots = snapshots.borrow_mut();
            if payload.phase == ScriptPhase::EndScene {
                snapshots.clear();
            } else {
                // A removed child can still read its last pose in onDestroy.
                for id in payload.dead_ids.iter().chain(payload.removed_ids) {
                    snapshots.remove(id);
                }
            }
        }
        Ok(commands)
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
