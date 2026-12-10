use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use phi_core::PauseReason;
use phi_input::{ButtonRecord, CursorMode, CursorState, InputDevice, InputSnapshot};
use rquickjs::{
    function::Func, Array, CatchResultExt, CaughtError, Coerced, Ctx, FromJs, Function, Object,
    Persistent, TypedArray, Value,
};

use crate::bridge::{RuntimeCommand, StepPayload};
use crate::commonjs_shim::COMMONJS_SHIM;
use crate::physics_calls::{PhysicsCallSlot, PHYSICS_GLOBAL};
use crate::protocol::{check_version, decode_commands, encode_step, PROTOCOL_GLOBAL, STEP_GLOBAL};
use crate::script_phase::ScriptPhase;
use crate::ScriptError;

const STEP_NATIVE_GLOBAL: &str = "__phiStepNative";
const RAY_NATIVE_GLOBAL: &str = "__phiRayNative";

#[derive(Default, Clone, Copy)]
pub(crate) struct JsSubTimings {
    pub parse_us: f64,
    pub sync_us: f64,
    pub active_us: f64,
    pub hooks_us: f64,
    pub flush_us: f64,
    pub stringify_us: f64,
}

pub struct QuickJsHost {
    // Persistent handles must drop BEFORE `context`, and `context` BEFORE `_runtime`.
    native_step: Option<Persistent<Function<'static>>>,
    json_step: Persistent<Function<'static>>,
    context: rquickjs::Context,
    _runtime: rquickjs::Runtime,
    physics: PhysicsCallSlot,
    last_js_timings: Rc<RefCell<JsSubTimings>>,
    profiling_enabled: Cell<bool>,
}

impl QuickJsHost {
    /// Loads a script bundle, and checks its script protocol version.
    pub fn new(bundled_js: &str) -> Result<Self, ScriptError> {
        let runtime = rquickjs::Runtime::new().map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let context =
            rquickjs::Context::full(&runtime).map_err(|e| ScriptError::Runtime(e.to_string()))?;

        let physics = PhysicsCallSlot::default();
        let calls = physics.clone();
        let ray_calls = physics.clone();
        let last_js_timings = Rc::new(RefCell::new(JsSubTimings::default()));
        let prof_slot = last_js_timings.clone();
        let origin = Instant::now();
        let (json_step, native_step) = context.with(|ctx| -> Result<_, ScriptError> {
            ctx.globals()
                .set(
                    PHYSICS_GLOBAL,
                    Func::from(move |input: String| calls.call(&input)),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            ctx.globals()
                .set(
                    RAY_NATIVE_GLOBAL,
                    Func::from(
                        move |ctx: Ctx<'_>,
                              args: rquickjs::function::Rest<f64>|
                              -> rquickjs::Result<Option<Vec<f64>>> {
                            if args.len() < 8 {
                                return Ok(None);
                            }
                            match ray_calls.intersect_ray_native(
                                phi_core::Vec3::new(args[0] as f32, args[1] as f32, args[2] as f32),
                                phi_core::Vec3::new(args[3] as f32, args[4] as f32, args[5] as f32),
                                args[6] as f32,
                                args[7] != 0.0,
                            ) {
                                Ok(hit) => Ok(hit.map(|h| h.to_vec())),
                                Err(msg) => Err(ctx.throw(
                                    rquickjs::String::from_str(ctx.clone(), &msg)?.into_value(),
                                )),
                            }
                        },
                    ),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            ctx.globals()
                .set(
                    "__phiNowUs",
                    Func::from(move || origin.elapsed().as_secs_f64() * 1e6),
                )
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            ctx.globals()
                .set(
                    "__phiReportTimings",
                    Func::from(move |p: f64, s: f64, a: f64, h: f64, f: f64, st: f64| {
                        *prof_slot.borrow_mut() = JsSubTimings {
                            parse_us: p,
                            sync_us: s,
                            active_us: a,
                            hooks_us: h,
                            flush_us: f,
                            stringify_us: st,
                        };
                    }),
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
            let step_fn: Function = ctx
                .globals()
                .get(STEP_GLOBAL)
                .map_err(missing_step_function)?;
            let version: Value = ctx
                .globals()
                .get(PROTOCOL_GLOBAL)
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            check_version(version.as_int().and_then(|v| u32::try_from(v).ok()))?;
            let default_step: Option<Value> = ctx.globals().get("__phiDefaultStep").ok();
            let step_is_unwrapped = default_step
                .as_ref()
                .is_some_and(|orig| orig == step_fn.as_value());
            let native_fn = if step_is_unwrapped {
                ctx.globals()
                    .get::<_, Option<Function>>(STEP_NATIVE_GLOBAL)
                    .ok()
                    .flatten()
                    .map(|f| Persistent::save(&ctx, f))
            } else {
                None
            };
            Ok((Persistent::save(&ctx, step_fn), native_fn))
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
            physics,
            last_js_timings,
            profiling_enabled: Cell::new(false),
            native_step,
            json_step,
        })
    }

    pub(crate) fn physics(&self) -> &PhysicsCallSlot {
        &self.physics
    }

    pub(crate) fn last_js_timings(&self) -> JsSubTimings {
        *self.last_js_timings.borrow()
    }

    fn sync_profiling_flag(&self, ctx: &Ctx<'_>, enabled: bool) {
        if self.profiling_enabled.get() != enabled {
            let _ = ctx.globals().set("__phiProfile", enabled);
            self.profiling_enabled.set(enabled);
        }
    }

    pub fn step(&self, payload: &StepPayload<'_>) -> Result<Vec<RuntimeCommand>, ScriptError> {
        let (cmds, _, _, _) = self.step_inner(payload, false)?;
        Ok(cmds)
    }

    pub(crate) fn step_timed(
        &self,
        payload: &StepPayload<'_>,
    ) -> Result<(Vec<RuntimeCommand>, u64, u64, u64), ScriptError> {
        self.step_inner(payload, true)
    }

    fn step_inner(
        &self,
        payload: &StepPayload<'_>,
        profiled: bool,
    ) -> Result<(Vec<RuntimeCommand>, u64, u64, u64), ScriptError> {
        if let Some(native_fn) = &self.native_step {
            return self.step_native(native_fn, payload, profiled);
        }

        let t0 = profiled.then(Instant::now);
        let payload_json = encode_step(payload)?;
        let encode_ns = t0.map_or(0, |t| t.elapsed().as_nanos() as u64);

        let t1 = profiled.then(Instant::now);
        let out_json: String = self.context.with(|ctx| -> Result<String, ScriptError> {
            self.sync_profiling_flag(&ctx, profiled);
            let step_fn = self
                .json_step
                .clone()
                .restore(&ctx)
                .map_err(missing_step_function)?;
            step_fn.call((payload_json,)).catch(&ctx).map_err(|error| {
                ScriptError::Runtime(format!("component step error: {}", exception_text(error)))
            })
        })?;
        let js_exec_ns = t1.map_or(0, |t| t.elapsed().as_nanos() as u64);

        let t2 = profiled.then(Instant::now);
        let cmds = decode_commands(&out_json)?;
        let decode_ns = t2.map_or(0, |t| t.elapsed().as_nanos() as u64);
        Ok((cmds, encode_ns, js_exec_ns, decode_ns))
    }

    fn step_native(
        &self,
        native_fn: &Persistent<Function<'static>>,
        payload: &StepPayload<'_>,
        profiled: bool,
    ) -> Result<(Vec<RuntimeCommand>, u64, u64, u64), ScriptError> {
        self.context.with(|ctx| {
            self.sync_profiling_flag(&ctx, profiled);
            let t0 = profiled.then(Instant::now);
            let js_payload = build_native_payload(&ctx, payload)
                .map_err(|e| ScriptError::Runtime(format!("native payload build failed: {e}")))?;
            let encode_ns = t0.map_or(0, |t| t.elapsed().as_nanos() as u64);

            let t1 = profiled.then(Instant::now);
            let step_fn = native_fn
                .clone()
                .restore(&ctx)
                .map_err(missing_step_function)?;
            let out_obj: Object = step_fn.call((js_payload,)).catch(&ctx).map_err(|error| {
                ScriptError::Runtime(format!("component step error: {}", exception_text(error)))
            })?;
            let js_exec_ns = t1.map_or(0, |t| t.elapsed().as_nanos() as u64);

            let t2 = profiled.then(Instant::now);
            let cmds = read_native_output(&ctx, &out_obj)?;
            let decode_ns = t2.map_or(0, |t| t.elapsed().as_nanos() as u64);
            Ok((cmds, encode_ns, js_exec_ns, decode_ns))
        })
    }
}

#[inline]
fn f32_as_json_f64(v: f32) -> f64 {
    // Fast-path for exact common values (0.0, 1.0, -1.0, and default 60 Hz step 1/60).
    if v == 0.0 || v == 1.0 || v == -1.0 {
        return v as f64;
    }
    if v == 1.0 / 60.0 {
        return 0.016666668;
    }
    serde_json::to_string(&v)
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(v as f64)
}

fn build_native_payload<'js>(ctx: &Ctx<'js>, p: &StepPayload<'_>) -> rquickjs::Result<Object<'js>> {
    let obj = Object::new(ctx.clone())?;
    let empty_arr = Array::new(ctx.clone())?;

    let phase_str = match p.phase {
        ScriptPhase::FixedUpdate => "fixed_update",
        ScriptPhase::Physics => "physics",
        ScriptPhase::Update => "update",
        ScriptPhase::EndScene => "end_scene",
    };
    obj.set("phase", phase_str)?;
    // Match serde_json's shortest-decimal f32->JSON->JS f64 representation for exact replay parity.
    obj.set("dt", f32_as_json_f64(p.dt))?;
    obj.set("fixed_dt", f32_as_json_f64(p.fixed_dt))?;
    obj.set("fixed_fraction", f32_as_json_f64(p.fixed_fraction))?;
    obj.set("interpolation_enabled", p.interpolation_enabled)?;
    obj.set("elapsed", p.elapsed)?;
    obj.set("frame", p.frame as f64)?;
    obj.set("paused", p.paused)?;
    match p.pause_reason {
        None => obj.set("pause_reason", Value::new_null(ctx.clone()))?,
        Some(PauseReason::Game) => obj.set("pause_reason", "game")?,
        Some(PauseReason::Focus) => obj.set("pause_reason", "focus")?,
        Some(PauseReason::Loading) => obj.set("pause_reason", "loading")?,
    }
    obj.set("can_quit", p.can_quit)?;
    obj.set("stale_tree", p.stale_tree)?;
    obj.set("last_step_failed", p.last_step_failed)?;

    // viewport
    let vp = Object::new(ctx.clone())?;
    vp.set("width", p.viewport.width as f64)?;
    vp.set("height", p.viewport.height as f64)?;
    vp.set("scale", p.viewport.scale as f64)?;
    vp.set("text_scale", p.viewport.text_scale as f64)?;
    obj.set("viewport", vp)?;

    // input
    obj.set("input", build_native_input(ctx, &p.input)?)?;

    // collision_layers (only when changed)
    if let Some(layers) = &p.collision_layers {
        let arr = Array::new(ctx.clone())?;
        for (i, l) in layers.iter().enumerate() {
            arr.set(i, l.as_str())?;
        }
        obj.set("collision_layers", arr)?;
    }

    // sound_paths (only when changed)
    if let Some(paths) = p.sound_paths {
        let arr = Array::new(ctx.clone())?;
        for (i, s) in paths.iter().enumerate() {
            arr.set(i, s.as_str())?;
        }
        obj.set("sound_paths", arr)?;
    }

    // image_sizes (only when changed)
    if let Some(sizes) = &p.image_sizes {
        let map = Object::new(ctx.clone())?;
        for (k, [w, h]) in sizes {
            let pair = Array::new(ctx.clone())?;
            pair.set(0, *w as f64)?;
            pair.set(1, *h as f64)?;
            map.set(k.as_str(), pair)?;
        }
        obj.set("image_sizes", map)?;
    }

    // Cold/complex fields: reuse empty array when empty, json_parse only when non-empty.
    if p.new_entities.is_empty() {
        obj.set("new_entities", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.new_entities).unwrap();
        obj.set("new_entities", ctx.json_parse(json)?)?;
    }
    if p.prefabs.is_none() {
        obj.set("prefabs", Value::new_null(ctx.clone()))?;
    } else {
        let json = serde_json::to_string(&p.prefabs).unwrap();
        obj.set("prefabs", ctx.json_parse(json)?)?;
    }
    if p.ui_events.is_empty() {
        obj.set("ui_events", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.ui_events).unwrap();
        obj.set("ui_events", ctx.json_parse(json)?)?;
    }
    if p.asset_states.is_empty() {
        obj.set("asset_states", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.asset_states).unwrap();
        obj.set("asset_states", ctx.json_parse(json)?)?;
    }
    if p.physics_events.is_empty() {
        obj.set("physics_events", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.physics_events).unwrap();
        obj.set("physics_events", ctx.json_parse(json)?)?;
    }
    if p.local_transforms.is_empty() {
        obj.set("local_transforms", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.local_transforms).unwrap();
        obj.set("local_transforms", ctx.json_parse(json)?)?;
    }
    if p.parent_updates.is_empty() {
        obj.set("parent_updates", empty_arr.clone())?;
    } else {
        let json = serde_json::to_string(&p.parent_updates).unwrap();
        obj.set("parent_updates", ctx.json_parse(json)?)?;
    }

    // Simple integer lists
    set_i64_array(ctx, &obj, "dead_ids", &p.dead_ids, &empty_arr)?;
    set_i64_array(ctx, &obj, "removed_ids", p.removed_ids, &empty_arr)?;
    set_i64_array(ctx, &obj, "rejected_spawns", p.rejected_spawns, &empty_arr)?;

    // Hot bulk arrays via TypedArray<f64> (single memcpy!)
    if p.world_transforms.is_empty() {
        obj.set("world_transforms", empty_arr.clone())?;
    } else {
        let all_3d_only = p
            .world_transforms
            .iter()
            .all(|u| u.transforms.transform3d.is_some() && u.transforms.transform2d.is_none());
        if all_3d_only {
            let mut flat = Vec::with_capacity(p.world_transforms.len() * 12);
            for u in p.world_transforms {
                let t = u.transforms.transform3d.unwrap();
                flat.extend_from_slice(&[
                    u.id as f64,
                    if u.is_use_local() { 1.0 } else { 0.0 },
                    t.x as f64,
                    t.y as f64,
                    t.z as f64,
                    t.rotation[0] as f64,
                    t.rotation[1] as f64,
                    t.rotation[2] as f64,
                    t.rotation[3] as f64,
                    t.scale_x as f64,
                    t.scale_y as f64,
                    t.scale_z as f64,
                ]);
            }
            obj.set("world_transforms", empty_arr.clone())?;
            obj.set(
                "world_t3d_flat",
                TypedArray::<f64>::new_copy(ctx.clone(), &flat)?,
            )?;
        } else {
            let json = serde_json::to_string(&p.world_transforms).unwrap();
            obj.set("world_transforms", ctx.json_parse(json)?)?;
        }
    }

    if p.body_poses.is_empty() {
        obj.set("body_poses", empty_arr.clone())?;
    } else {
        let mut flat = Vec::with_capacity(p.body_poses.len() * 14);
        for pose in &p.body_poses {
            flat.extend_from_slice(&[
                pose.id as f64,
                pose.position[0] as f64,
                pose.position[1] as f64,
                pose.position[2] as f64,
                pose.rotation[0] as f64,
                pose.rotation[1] as f64,
                pose.rotation[2] as f64,
                pose.rotation[3] as f64,
                pose.linear_velocity[0] as f64,
                pose.linear_velocity[1] as f64,
                pose.linear_velocity[2] as f64,
                pose.angular_velocity[0] as f64,
                pose.angular_velocity[1] as f64,
                pose.angular_velocity[2] as f64,
            ]);
        }
        obj.set("body_poses", empty_arr.clone())?;
        obj.set(
            "body_poses_flat",
            TypedArray::<f64>::new_copy(ctx.clone(), &flat)?,
        )?;
    }

    if p.interpolated_poses.is_empty() {
        obj.set("interpolated_poses", empty_arr.clone())?;
    } else {
        let mut flat = Vec::with_capacity(p.interpolated_poses.len() * 7);
        for pose in &p.interpolated_poses {
            flat.extend_from_slice(&[
                pose.id as f64,
                pose.previous_position[0] as f64,
                pose.previous_position[1] as f64,
                pose.previous_position[2] as f64,
                pose.current_position[0] as f64,
                pose.current_position[1] as f64,
                pose.current_position[2] as f64,
            ]);
        }
        obj.set("interpolated_poses", empty_arr.clone())?;
        obj.set(
            "interpolated_poses_flat",
            TypedArray::<f64>::new_copy(ctx.clone(), &flat)?,
        )?;
    }

    Ok(obj)
}

fn set_i64_array<'js>(
    ctx: &Ctx<'js>,
    obj: &Object<'js>,
    key: &str,
    slice: &[i64],
    empty: &Array<'js>,
) -> rquickjs::Result<()> {
    if slice.is_empty() {
        obj.set(key, empty.clone())
    } else {
        let arr = Array::new(ctx.clone())?;
        for (i, &id) in slice.iter().enumerate() {
            arr.set(i, id as f64)?;
        }
        obj.set(key, arr)
    }
}

fn build_native_input<'js>(ctx: &Ctx<'js>, input: &InputSnapshot) -> rquickjs::Result<Object<'js>> {
    let obj = Object::new(ctx.clone())?;
    obj.set("step", input.step as f64)?;

    let actions = Object::new(ctx.clone())?;
    for (name, rec) in &input.actions {
        actions.set(name.as_str(), build_button_record(ctx, *rec)?)?;
    }
    obj.set("actions", actions)?;

    let keys = Object::new(ctx.clone())?;
    for (key, rec) in &input.keys {
        let key_name = format!("{key:?}");
        keys.set(key_name.as_str(), build_button_record(ctx, *rec)?)?;
    }
    obj.set("keys", keys)?;

    let axes = Object::new(ctx.clone())?;
    for (name, &val) in &input.axes {
        axes.set(name.as_str(), f32_as_json_f64(val))?;
    }
    obj.set("axes", axes)?;

    let mouse_ndc = Array::new(ctx.clone())?;
    mouse_ndc.set(0, f32_as_json_f64(input.mouse_ndc[0]))?;
    mouse_ndc.set(1, f32_as_json_f64(input.mouse_ndc[1]))?;
    obj.set("mouse_ndc", mouse_ndc)?;

    let mouse_delta = Array::new(ctx.clone())?;
    mouse_delta.set(0, f32_as_json_f64(input.mouse_delta[0]))?;
    mouse_delta.set(1, f32_as_json_f64(input.mouse_delta[1]))?;
    obj.set("mouse_delta", mouse_delta)?;

    let step_mouse_delta = Array::new(ctx.clone())?;
    step_mouse_delta.set(0, f32_as_json_f64(input.step_mouse_delta[0]))?;
    step_mouse_delta.set(1, f32_as_json_f64(input.step_mouse_delta[1]))?;
    obj.set("step_mouse_delta", step_mouse_delta)?;

    let cursor_mode = match input.cursor_mode {
        CursorMode::Free => "free",
        CursorMode::Hidden => "hidden",
        CursorMode::Locked => "locked",
    };
    obj.set("cursor_mode", cursor_mode)?;

    let cursor_state = match input.cursor_state {
        CursorState::Free => "free",
        CursorState::Hidden => "hidden",
        CursorState::Pending => "pending",
        CursorState::Locked => "locked",
    };
    obj.set("cursor_state", cursor_state)?;

    let last_device = match input.last_device {
        InputDevice::Keyboard => "keyboard",
        InputDevice::Mouse => "mouse",
        InputDevice::Gamepad => "gamepad",
    };
    obj.set("last_device", last_device)?;
    Ok(obj)
}

fn build_button_record<'js>(ctx: &Ctx<'js>, rec: ButtonRecord) -> rquickjs::Result<Object<'js>> {
    let obj = Object::new(ctx.clone())?;
    obj.set("down", rec.down)?;
    obj.set("pressed", rec.pressed)?;
    obj.set("released", rec.released)?;
    match rec.pressed_step {
        Some(s) => obj.set("pressed_step", s as f64)?,
        None => obj.set("pressed_step", Value::new_null(ctx.clone()))?,
    }
    match rec.released_step {
        Some(s) => obj.set("released_step", s as f64)?,
        None => obj.set("released_step", Value::new_null(ctx.clone()))?,
    }
    Ok(obj)
}

fn read_native_output<'js>(
    ctx: &Ctx<'js>,
    out: &Object<'js>,
) -> Result<Vec<RuntimeCommand>, ScriptError> {
    let mut cmds = Vec::new();

    // 1. Direct TypedArray reads for 3D and 2D transform batches (zero JSON!)
    let t3d_ids_val: Value = out
        .get("t3dIds")
        .map_err(|e| ScriptError::Runtime(e.to_string()))?;
    if !t3d_ids_val.is_null() && !t3d_ids_val.is_undefined() {
        let ids_ta = TypedArray::<f64>::from_value(t3d_ids_val)
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let data_ta: TypedArray<f32> = out
            .get("t3dData")
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let ids_bytes = ids_ta
            .as_bytes()
            .ok_or_else(|| ScriptError::Runtime("detached t3dIds buffer".to_owned()))?;
        let data_bytes = data_ta
            .as_bytes()
            .ok_or_else(|| ScriptError::Runtime("detached t3dData buffer".to_owned()))?;
        let ids = ids_bytes
            .chunks_exact(8)
            .map(|c| f64::from_ne_bytes(c.try_into().unwrap()) as i64)
            .collect();
        let data = data_bytes
            .chunks_exact(4)
            .map(|c| f32::from_ne_bytes(c.try_into().unwrap()))
            .collect();
        cmds.push(RuntimeCommand::SyncT3dBatch { ids, data });
    }

    let t2d_ids_val: Value = out
        .get("t2dIds")
        .map_err(|e| ScriptError::Runtime(e.to_string()))?;
    if !t2d_ids_val.is_null() && !t2d_ids_val.is_undefined() {
        let ids_ta = TypedArray::<f64>::from_value(t2d_ids_val)
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let data_ta: TypedArray<f32> = out
            .get("t2dData")
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let ids_bytes = ids_ta
            .as_bytes()
            .ok_or_else(|| ScriptError::Runtime("detached t2dIds buffer".to_owned()))?;
        let data_bytes = data_ta
            .as_bytes()
            .ok_or_else(|| ScriptError::Runtime("detached t2dData buffer".to_owned()))?;
        let ids = ids_bytes
            .chunks_exact(8)
            .map(|c| f64::from_ne_bytes(c.try_into().unwrap()) as i64)
            .collect();
        let data = data_bytes
            .chunks_exact(4)
            .map(|c| f32::from_ne_bytes(c.try_into().unwrap()))
            .collect();
        cmds.push(RuntimeCommand::SyncT2dBatch { ids, data });
    }

    // 2. Remaining commands array: fast native decode for common ops, JSON fallback for rare ops.
    let js_cmds: Array = out
        .get("cmds")
        .map_err(|e| ScriptError::Runtime(e.to_string()))?;
    let len = js_cmds.len();
    if len == 0 {
        return Ok(cmds);
    }

    let mut fallback_indices: Vec<usize> = Vec::new();
    let mut parsed_slots: Vec<Option<RuntimeCommand>> = Vec::with_capacity(len);
    for i in 0..len {
        let val: Value = js_cmds
            .get(i)
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        if let Some(cmd) = try_decode_fast_command(&val) {
            parsed_slots.push(Some(cmd));
        } else {
            parsed_slots.push(None);
            fallback_indices.push(i);
        }
    }

    if !fallback_indices.is_empty() {
        let fallback_arr =
            Array::new(ctx.clone()).map_err(|e| ScriptError::Runtime(e.to_string()))?;
        for (pos, &idx) in fallback_indices.iter().enumerate() {
            let val: Value = js_cmds
                .get(idx)
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
            fallback_arr
                .set(pos, val)
                .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        }
        let json_str = ctx
            .json_stringify(fallback_arr.into_value())
            .map_err(|e| ScriptError::Runtime(e.to_string()))?
            .ok_or_else(|| ScriptError::Runtime("failed to stringify commands".to_owned()))?
            .to_string()
            .map_err(|e| ScriptError::Runtime(e.to_string()))?;
        let decoded = decode_commands(&json_str)?;
        for (idx, cmd) in fallback_indices.into_iter().zip(decoded) {
            parsed_slots[idx] = Some(cmd);
        }
    }

    // Note: if any `Spawn`/`SpawnPrefab` was in `cmds`, JS puts transforms into `cmds` in exact
    // order (useNativeBatch = false), so `cmds` is empty here before extending `parsed_slots`.
    cmds.extend(parsed_slots.into_iter().flatten());
    Ok(cmds)
}

fn try_decode_fast_command(val: &Value<'_>) -> Option<RuntimeCommand> {
    let obj = val.as_object()?;
    let op: String = obj.get("op").ok()?;
    match op.as_str() {
        "set_camera_3d" => {
            let pos: Array = obj.get("position").ok()?;
            let tgt: Array = obj.get("target").ok()?;
            let fov: Option<f64> = obj.get("fov_y_degrees").ok()?;
            Some(RuntimeCommand::SetCamera3d {
                position: [
                    pos.get::<f64>(0).ok()? as f32,
                    pos.get::<f64>(1).ok()? as f32,
                    pos.get::<f64>(2).ok()? as f32,
                ],
                target: [
                    tgt.get::<f64>(0).ok()? as f32,
                    tgt.get::<f64>(1).ok()? as f32,
                    tgt.get::<f64>(2).ok()? as f32,
                ],
                fov_y_degrees: fov.map(|v| v as f32),
            })
        }
        "set_camera_2d" => {
            let x: f64 = obj.get("x").ok()?;
            let y: f64 = obj.get("y").ok()?;
            let half_height: Option<f64> = obj.get("half_height").ok()?;
            Some(RuntimeCommand::SetCamera2d {
                x: x as f32,
                y: y as f32,
                half_height: half_height.map(|v| v as f32),
            })
        }
        "despawn" => {
            let id: f64 = obj.get("id").ok()?;
            Some(RuntimeCommand::Despawn { id: id as i64 })
        }
        "play_sound" => {
            let id: f64 = obj.get("id").ok()?;
            let path: String = obj.get("path").ok()?;
            let volume: f64 = obj.get("volume").ok()?;
            let looped: bool = obj.get("loop").ok()?;
            Some(RuntimeCommand::PlaySound {
                id: id as u64,
                path,
                volume: volume as f32,
                looped,
            })
        }
        "stop_sound" => {
            let id: f64 = obj.get("id").ok()?;
            Some(RuntimeCommand::StopSound { id: id as u64 })
        }
        "reset_interpolation" => {
            let id: f64 = obj.get("id").ok()?;
            Some(RuntimeCommand::ResetInterpolation { id: id as i64 })
        }
        "apply_impulse" => {
            let id: f64 = obj.get("id").ok()?;
            let imp: Array = obj.get("impulse").ok()?;
            Some(RuntimeCommand::ApplyImpulse {
                id: id as i64,
                impulse: [
                    imp.get::<f64>(0).ok()? as f32,
                    imp.get::<f64>(1).ok()? as f32,
                    imp.get::<f64>(2).ok()? as f32,
                ],
            })
        }
        "set_paused" => {
            let paused: bool = obj.get("paused").ok()?;
            Some(RuntimeCommand::SetPaused { paused })
        }
        "set_text_scale" => {
            let scale: f64 = obj.get("scale").ok()?;
            Some(RuntimeCommand::SetTextScale {
                scale: scale as f32,
            })
        }
        "ui_update" => {
            let id_num: f64 = obj.get("id").ok()?;
            let props_obj: Object = obj.get("props").ok()?;
            let mut props = serde_json::Map::new();
            for prop in props_obj.props::<String, Value>() {
                let (k, v) = prop.ok()?;
                props.insert(k, js_value_to_json(&v)?);
            }
            Some(RuntimeCommand::UiUpdate {
                id: phi_ui::ElementId(id_num as u32),
                props,
            })
        }
        "sync_entity" => {
            // Fast path for partial sync_entity containing any subset of point_light / mesh3d / sprite2d.
            let id: f64 = obj.get("id").ok()?;
            let has_other = !is_absent(obj, "transform2d")
                || !is_absent(obj, "transform3d")
                || !is_absent(obj, "spot_light")
                || !is_absent(obj, "body")
                || !is_absent(obj, "collider2d")
                || !is_absent(obj, "collider3d")
                || !is_absent(obj, "character_body");
            if has_other {
                return None;
            }
            let point_light = if is_absent(obj, "point_light") {
                None
            } else {
                Some(decode_point_light_native(
                    &obj.get::<_, Object>("point_light").ok()?,
                )?)
            };
            let mesh3d = if is_absent(obj, "mesh3d") {
                None
            } else {
                Some(decode_mesh3d_native(&obj.get::<_, Object>("mesh3d").ok()?)?)
            };
            let sprite2d = if is_absent(obj, "sprite2d") {
                None
            } else {
                Some(decode_sprite2d_native(
                    &obj.get::<_, Object>("sprite2d").ok()?,
                )?)
            };
            if point_light.is_none() && mesh3d.is_none() && sprite2d.is_none() {
                return None;
            }
            Some(RuntimeCommand::SyncEntity {
                id: id as i64,
                transform2d: None,
                sprite2d,
                transform3d: None,
                mesh3d,
                point_light,
                spot_light: None,
                physics: phi_scene::PhysicsFields::default(),
            })
        }
        "quit" => Some(RuntimeCommand::Quit),
        "log" => {
            let message: String = obj.get("message").ok()?;
            Some(RuntimeCommand::Log { message })
        }
        _ => None,
    }
}

fn decode_rgba_native(obj: &Object<'_>, key: &str) -> Option<[f32; 4]> {
    let col: Array = obj.get(key).ok()?;
    let c = [
        col.get::<f64>(0).ok()? as f32,
        col.get::<f64>(1).ok()? as f32,
        col.get::<f64>(2).ok()? as f32,
        col.get::<f64>(3).ok()? as f32,
    ];
    if c.iter().all(|v| v.is_finite()) {
        Some(c)
    } else {
        None
    }
}

fn decode_point_light_native(pl: &Object<'_>) -> Option<crate::bridge::WirePointLight> {
    let color = decode_rgba_native(pl, "color")?;
    let intensity = pl.get::<_, f64>("intensity").ok()? as f32;
    let radius = pl.get::<_, f64>("radius").ok()? as f32;
    let shadows: bool = pl.get("shadows").ok()?;
    let shadow_depth_bias = pl.get::<_, f64>("shadow_depth_bias").ok()? as f32;
    let shadow_normal_bias = pl.get::<_, f64>("shadow_normal_bias").ok()? as f32;
    if !intensity.is_finite()
        || !radius.is_finite()
        || !shadow_depth_bias.is_finite()
        || !shadow_normal_bias.is_finite()
    {
        return None;
    }
    Some(crate::bridge::WirePointLight {
        color,
        intensity,
        radius,
        shadows,
        shadow_depth_bias,
        shadow_normal_bias,
    })
}

fn decode_mesh3d_native(m: &Object<'_>) -> Option<crate::mesh_wire::WireMesh3D> {
    let has_mesh = !is_absent(m, "mesh");
    let has_shape = !is_absent(m, "shape");
    if has_mesh == has_shape {
        return None;
    }
    let source = if has_shape {
        let shape_str: String = m.get("shape").ok()?;
        let shape = match shape_str.as_str() {
            "cube" => phi_scene::MeshShape3D::Cube,
            "sphere" => phi_scene::MeshShape3D::Sphere,
            "plane" => phi_scene::MeshShape3D::Plane,
            "cylinder" => phi_scene::MeshShape3D::Cylinder,
            "pyramid" => phi_scene::MeshShape3D::Pyramid,
            _ => return None,
        };
        phi_scene::MeshFileSource::Shape(shape)
    } else {
        let mesh_str: String = m.get("mesh").ok()?;
        let mesh_path = phi_scene::MeshPath::new(&mesh_str).ok()?;
        phi_scene::MeshFileSource::Asset(mesh_path)
    };
    let albedo = decode_rgba_native(m, "albedo")?;
    let emissive = decode_rgba_native(m, "emissive")?;
    let metallic = m.get::<_, f64>("metallic").ok()? as f32;
    let roughness = m.get::<_, f64>("roughness").ok()? as f32;
    let emissive_strength = m.get::<_, f64>("emissive_strength").ok()? as f32;
    let alpha_cutoff = m.get::<_, f64>("alpha_cutoff").ok()? as f32;
    if !metallic.is_finite()
        || !roughness.is_finite()
        || !emissive_strength.is_finite()
        || !alpha_cutoff.is_finite()
        || alpha_cutoff < 0.0
    {
        return None;
    }
    let alpha_mode_str: String = m.get("alpha_mode").ok()?;
    let alpha_mode = match alpha_mode_str.as_str() {
        "opaque" => phi_scene::AlphaMode::Opaque,
        "mask" => phi_scene::AlphaMode::Mask,
        "blend" => phi_scene::AlphaMode::Blend,
        _ => return None,
    };
    let double_sided: bool = m.get("double_sided").ok()?;
    let visible: bool = m.get("visible").ok()?;
    Some(crate::mesh_wire::WireMesh3D {
        source,
        material: phi_scene::Material3D {
            albedo,
            metallic,
            roughness,
            emissive,
            emissive_strength,
            alpha_mode,
            alpha_cutoff,
            double_sided,
        },
        visible,
    })
}

fn decode_sprite2d_native(s: &Object<'_>) -> Option<crate::wire_sprite2d::WireSprite2D> {
    if !is_absent(s, "region") {
        // Fall back to serde for region sprites (rare).
        return None;
    }
    let color = decode_rgba_native(s, "color")?;
    let emissive = s.get::<_, f64>("emissive").ok()? as f32;
    if !emissive.is_finite() {
        return None;
    }
    let shape_str: String = s.get("shape").ok()?;
    let shape = match shape_str.as_str() {
        "quad" => phi_scene::Shape2D::Quad,
        "circle" => phi_scene::Shape2D::Circle,
        "ring" => phi_scene::Shape2D::Ring,
        "diamond" => phi_scene::Shape2D::Diamond,
        "triangle" => phi_scene::Shape2D::Triangle,
        _ => return None,
    };
    let visible: bool = s.get("visible").ok()?;
    let image = if is_absent(s, "image") {
        None
    } else {
        Some(s.get::<_, String>("image").ok()?)
    };
    let filter_str: String = s.get("filter").ok()?;
    let filter = match filter_str.as_str() {
        "smooth" => phi_scene::ImageFilter::Smooth,
        "pixelated" => phi_scene::ImageFilter::Pixelated,
        _ => return None,
    };
    Some(crate::wire_sprite2d::WireSprite2D {
        color,
        emissive,
        shape,
        visible,
        image,
        region: None,
        filter,
    })
}

fn is_absent(obj: &Object<'_>, key: &str) -> bool {
    match obj.get::<_, Value>(key) {
        Ok(v) => v.is_undefined() || v.is_null(),
        Err(_) => true,
    }
}

fn js_value_to_json(v: &Value<'_>) -> Option<serde_json::Value> {
    if v.is_null() || v.is_undefined() {
        return Some(serde_json::Value::Null);
    }
    if let Some(b) = v.as_bool() {
        return Some(serde_json::Value::Bool(b));
    }
    if let Some(i) = v.as_int() {
        return Some(serde_json::Value::Number(serde_json::Number::from(i)));
    }
    if let Some(f) = v.as_float() {
        if f.is_finite() && f.fract() == 0.0 {
            if f >= 0.0 && f <= (u64::MAX as f64) {
                return Some(serde_json::Value::Number(serde_json::Number::from(
                    f as u64,
                )));
            }
            if f >= (i64::MIN as f64) && f <= (i64::MAX as f64) {
                return Some(serde_json::Value::Number(serde_json::Number::from(
                    f as i64,
                )));
            }
        }
        return serde_json::Number::from_f64(f).map(serde_json::Value::Number);
    }
    if let Some(s) = v.as_string() {
        return s.to_string().ok().map(serde_json::Value::String);
    }
    if let Some(arr) = v.as_array() {
        let mut out = Vec::with_capacity(arr.len());
        for i in 0..arr.len() {
            let item: Value = arr.get(i).ok()?;
            out.push(js_value_to_json(&item)?);
        }
        return Some(serde_json::Value::Array(out));
    }
    None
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
