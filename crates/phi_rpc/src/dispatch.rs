use std::path::PathBuf;

use phi_core::{App, Time};
use phi_input::{InputState, SyntheticInput};
use phi_render::HeadlessRenderer;
use phi_scene::{
    Camera2D, Camera3D, PostProcessPatch, PostProcessSettings, SceneCommand, SpawnEntityArgs,
    SpawnMesh3DArgs, UpdateEntityArgs, apply_scene_command, export_scene, snapshot_entities,
};
use serde_json::{Value, json};

/// Stateful dispatcher executing Phi Engine's native JSON-RPC methods against an `App`.
pub struct RpcDispatcher {
    renderer: Option<HeadlessRenderer>,
    capture_width: u32,
    capture_height: u32,
}

impl Default for RpcDispatcher {
    fn default() -> Self {
        Self::new(1280, 720)
    }
}

impl RpcDispatcher {
    pub fn new(capture_width: u32, capture_height: u32) -> Self {
        Self {
            renderer: None,
            capture_width,
            capture_height,
        }
    }

    fn ensure_renderer(&mut self) -> Result<&HeadlessRenderer, String> {
        if self.renderer.is_none() {
            let r = HeadlessRenderer::new(self.capture_width, self.capture_height)
                .map_err(|e| e.to_string())?;
            self.renderer = Some(r);
        }
        Ok(self.renderer.as_ref().expect("renderer just initialized"))
    }

    pub fn dispatch(&mut self, app: &mut App, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "engine.state" => {
                let time = app.world.get_resource::<Time>().copied().unwrap_or_default();
                let camera2d = app
                    .world
                    .get_resource::<Camera2D>()
                    .copied()
                    .unwrap_or_default();
                let camera3d = app
                    .world
                    .get_resource::<Camera3D>()
                    .copied()
                    .unwrap_or_default();
                let post_process = app
                    .world
                    .get_resource::<PostProcessSettings>()
                    .copied()
                    .unwrap_or_default();
                Ok(json!({
                    "frame": time.frame,
                    "elapsed_seconds": time.elapsed,
                    "entity_count": app.world.entity_count(),
                    "plugins": app.registered_plugins(),
                    "camera2d": camera2d,
                    "camera3d": camera3d,
                    "post_process": post_process,
                }))
            }
            "scene.list" => {
                let entities = snapshot_entities(&app.world);
                Ok(json!({ "count": entities.len(), "entities": entities }))
            }
            "scene.spawn" => {
                let spawn: SpawnEntityArgs = serde_json::from_value(params)
                    .map_err(|e| format!("invalid spawn args: {e}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SpawnEntity(spawn))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "scene.spawn3d" => {
                let spawn: SpawnMesh3DArgs = serde_json::from_value(params)
                    .map_err(|e| format!("invalid spawn3d args: {e}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SpawnMesh3D(spawn))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "scene.update" => {
                let upd: UpdateEntityArgs = serde_json::from_value(params)
                    .map_err(|e| format!("invalid update args: {e}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::UpdateEntity(upd))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "scene.despawn" => {
                let id = params
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| "missing integer field 'id'".to_string())?;
                let res = apply_scene_command(&mut app.world, SceneCommand::DespawnEntity { id })
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "scene.export" => {
                let doc = export_scene(&app.world);
                serde_json::to_value(doc).map_err(|e| e.to_string())
            }
            "render.post_process" => {
                let patch: PostProcessPatch =
                    serde_json::from_value(params).map_err(|e| format!("invalid patch: {e}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SetPostProcess(patch))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "render.capture" => {
                let out_path = params
                    .get("output_path")
                    .and_then(|v| v.as_str())
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("/tmp/phi_viewport.png"));
                let renderer = self.ensure_renderer()?;
                renderer
                    .render_to_png(&app.world, &out_path)
                    .map_err(|e| e.to_string())?;
                let (width, height) = renderer.dimensions();
                Ok(json!({
                    "saved_path": out_path,
                    "width": width,
                    "height": height,
                    "entity_count": app.world.entity_count(),
                }))
            }
            "playtest.input" => {
                let active = params.get("active").and_then(|v| v.as_bool()).unwrap_or(true);
                let move_x = params.get("move_x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let move_y = params.get("move_y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let fire = params.get("fire").and_then(|v| v.as_bool()).unwrap_or(false);
                let dash = params.get("dash").and_then(|v| v.as_bool()).unwrap_or(false);
                let aim_x = params.get("aim_x").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                let aim_y = params.get("aim_y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;

                let input = app.world.resource_or_default::<InputState>();
                input.inject_synthetic(SyntheticInput {
                    active,
                    move_x,
                    move_y,
                    fire,
                    dash,
                    aim_x,
                    aim_y,
                });
                Ok(json!({ "actions": input.actions }))
            }
            "playtest.step" => {
                let count = params.get("count").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
                let dt = params
                    .get("dt")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0 / 60.0) as f32;
                let clamped = count.min(3600);
                app.step_frames(clamped, dt);
                let time = app.world.get_resource::<Time>().copied().unwrap_or_default();
                Ok(json!({
                    "stepped": clamped,
                    "frame": time.frame,
                    "elapsed_seconds": time.elapsed,
                    "entity_count": app.world.entity_count(),
                }))
            }
            _ => Err(format!("unknown RPC method: {method}")),
        }
    }
}
