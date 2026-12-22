use phi_core::{App, Time, Vec2};
use phi_input::{InputPhase, InputSnapshot, InputState};
use phi_render::{
    Confirm, DisplayControl, DisplaySettingsPatch, FrameStats, GraphicsPatch, GraphicsSettings,
    RenderInfo, RenderPreference, RenderSettings,
};
use phi_render_wgpu::RenderError;
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, snapshot_entities, snapshot_tree,
    Camera2D, Camera3D, EnvironmentPatch, PostProcessPatch, PostProcessSettings, ProjectPath,
    SceneCommand, SetSpotLightArgs, ShadowMarkerPatch, SpawnEntityArgs, SpawnMesh3DArgs,
    SpawnSpotLightArgs, UpdateEntityArgs,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use crate::capture_renderer::{CaptureError, CaptureRenderer};
use crate::graphics_status::GraphicsStatus;
use crate::project_folder::ProjectFolder;
use crate::{validate_rpc_params, RpcErrorObject};

mod capture;
mod render_textures;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RenderLevelArgs {
    level: Option<RenderPreference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShadowMarkerArgs {
    id: u64,
    patch: Map<String, Value>,
}

/// A request with no params can still use the default of each value.
fn object_params(params: Value) -> Value {
    if params.is_null() {
        json!({})
    } else {
        params
    }
}

fn parse_settings_patch<T: serde::de::DeserializeOwned>(
    params: Value,
    name: &str,
) -> Result<T, String> {
    let params = object_params(params);
    let values = params
        .as_object()
        .ok_or_else(|| format!("invalid {name} settings: expected an object"))?;
    if let Some((field, _)) = values.iter().find(|(_, value)| value.is_null()) {
        return Err(format!("invalid {name} settings: {field} cannot be null"));
    }
    serde_json::from_value(params).map_err(|error| format!("invalid {name} settings: {error}"))
}

/// Stateful dispatcher executing Phi Engine's native JSON-RPC methods against an `App`.
pub struct RpcDispatcher {
    renderer: Option<(RenderPreference, CaptureRenderer)>,
    owns_render_info: bool,
    capture_width: u32,
    capture_height: u32,
    project: ProjectFolder,
}

impl RpcDispatcher {
    pub fn new(capture_width: u32, capture_height: u32, project: ProjectFolder) -> Self {
        Self {
            renderer: None,
            owns_render_info: false,
            capture_width,
            capture_height,
            project,
        }
    }

    fn ensure_renderer(
        &mut self,
        preference: RenderPreference,
    ) -> Result<&mut CaptureRenderer, String> {
        let entry = match self.renderer.take() {
            Some((current, renderer)) if current == preference => (current, renderer),
            previous => {
                match CaptureRenderer::new(self.capture_width, self.capture_height, preference) {
                    Ok(renderer) => (preference, renderer),
                    Err(error) => {
                        self.renderer = previous;
                        return Err(error);
                    }
                }
            }
        };
        Ok(&mut self.renderer.insert(entry).1)
    }

    fn capture_png<T>(
        &mut self,
        preference: RenderPreference,
        mut draw: impl FnMut(&mut CaptureRenderer) -> Result<T, CaptureError>,
    ) -> Result<T, String> {
        let result = match draw(self.ensure_renderer(preference)?) {
            Err(error @ CaptureError::Gpu(RenderError::DeviceLost(_))) => {
                tracing::warn!(%error, "Capture lost its GPU device; rebuilding the renderer");
                self.renderer = None;
                draw(self.ensure_renderer(preference)?)
            }
            result => result,
        };
        if matches!(
            result,
            Err(CaptureError::Gpu(
                RenderError::DeviceLost(_)
                    | RenderError::GpuValidation(_)
                    | RenderError::GpuInternal(_)
                    | RenderError::GpuOutOfMemory(_)
            ))
        ) {
            self.renderer = None;
        }
        result.map_err(|error| error.to_string())
    }

    fn render_level(&mut self, app: &mut App, args: RenderLevelArgs) -> Result<Value, String> {
        let current = app.world.resource_or_default::<RenderSettings>().level;
        let requested = args.level.unwrap_or(current);
        let info = self.render_info(app, requested)?;
        app.world.resource_or_default::<RenderSettings>().level = requested;
        Ok(json!({ "level": info.level, "adapter": info.adapter, "requested": requested }))
    }

    fn window_render_info<'a>(&self, app: &'a App) -> Option<&'a RenderInfo> {
        if self.owns_render_info {
            None
        } else {
            app.world.get_resource::<RenderInfo>()
        }
    }

    fn render_info(
        &mut self,
        app: &mut App,
        requested: RenderPreference,
    ) -> Result<RenderInfo, String> {
        Ok(match self.window_render_info(app) {
            Some(info) => info.clone(),
            _ => {
                let renderer = self.ensure_renderer(requested)?;
                let info = renderer.info();
                app.world.insert_resource(renderer.frame_stats());
                app.world.insert_resource(info.clone());
                self.owns_render_info = true;
                info
            }
        })
    }

    fn render_stats(&mut self, app: &mut App) -> Result<Value, String> {
        let stats = match self.window_render_info(app) {
            Some(info) => app
                .world
                .get_resource::<FrameStats>()
                .cloned()
                .unwrap_or_else(|| FrameStats::new(info.clone())),
            _ => {
                let preference = app.world.resource_or_default::<RenderSettings>().level;
                let renderer = self.ensure_renderer(preference)?;
                let stats = renderer.frame_stats();
                app.world.insert_resource(renderer.info());
                app.world.insert_resource(stats.clone());
                self.owns_render_info = true;
                stats
            }
        };
        serde_json::to_value(stats).map_err(|error| error.to_string())
    }

    pub fn dispatch(
        &mut self,
        app: &mut App,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        self.dispatch_with_code(app, method, params)
            .map_err(|error| error.message)
    }

    /// Runs a request and preserves the wire error code.
    pub fn dispatch_with_code(
        &mut self,
        app: &mut App,
        method: &str,
        params: Value,
    ) -> Result<Value, RpcErrorObject> {
        validate_rpc_params(method, &params)?;
        let params = object_params(params);
        match method {
            "animation.play" => crate::animation::play(&mut app.world, params),
            "animation.state" => crate::animation::state(&app.world, params),
            "animation.set_layer" => crate::animation::set_layer(&mut app.world, params),
            "animation.stop" => crate::animation::stop(&mut app.world, params),
            "animation.markers" => crate::animation::markers(&app.world, params),
            "animation.set_markers" => crate::animation::set_markers(&mut app.world, params),
            "particles.set" => crate::particles::set(&mut app.world, params),
            "particles.clear" => crate::particles::clear(&mut app.world, params),
            "particles.set_emitter" => crate::particles::set_emitter(&mut app.world, params),
            "particles.burst" => crate::particles::burst(&mut app.world, params),
            "particles.state" => crate::particles::state(&app.world, params),
            "particles.effects" => crate::particle_effects::effects(&app.world),
            "audio.state" => crate::audio::state(&app.world),
            "audio.play" => crate::audio::play(&mut app.world, params),
            "audio.stop" => crate::audio::stop(&mut app.world, params),
            "audio.set_sound_volume" => crate::audio::set_sound_volume(&mut app.world, params),
            "audio.set_volume" => crate::audio::set_volume(&mut app.world, params),
            "audio.set_bus" => crate::audio::set_bus(&mut app.world, params),
            "audio.stop_bus" => crate::audio::stop_bus(&mut app.world, params),
            "ui.fonts" => crate::ui::fonts(&app.world),
            "prefab.export" => crate::prefab_export::export(&app.world, &self.project, params),
            _ => self
                .dispatch_validated(app, method, params)
                .map_err(RpcErrorObject::server_error),
        }
    }

    fn dispatch_validated(
        &mut self,
        app: &mut App,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        match method {
            "engine.state" => {
                let time = app
                    .world
                    .get_resource::<Time>()
                    .copied()
                    .unwrap_or_default();
                let layers = phi_scene::view_layer_names(&app.world);
                let camera2d = app
                    .world
                    .get_resource::<Camera2D>()
                    .copied()
                    .unwrap_or_default()
                    .to_file(layers)
                    .map_err(|error| error.to_string())?;
                let camera3d = app
                    .world
                    .get_resource::<Camera3D>()
                    .copied()
                    .unwrap_or_default()
                    .to_file(layers)
                    .map_err(|error| error.to_string())?;
                let post_process = app
                    .world
                    .get_resource::<PostProcessSettings>()
                    .copied()
                    .unwrap_or_default();
                let environment = crate::environment_state::EnvironmentState::read(&app.world);
                Ok(json!({
                    "frame": time.frame,
                    "elapsed_seconds": time.elapsed,
                    "entity_count": app.world.entity_count(),
                    "plugins": app.registered_plugins(),
                    "camera2d": camera2d,
                    "camera3d": camera3d,
                    "post_process": post_process,
                    "environment": environment,
                }))
            }
            "scene.list" => {
                let entities = snapshot_entities(&app.world).map_err(|error| error.to_string())?;
                Ok(json!({ "count": entities.len(), "entities": entities }))
            }
            "scene.tree" => {
                serde_json::to_value(snapshot_tree(&app.world).map_err(|error| error.to_string())?)
                    .map_err(|error| error.to_string())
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
            "scene.spawn_spot_light" => {
                let spawn: SpawnSpotLightArgs = serde_json::from_value(params)
                    .map_err(|error| format!("invalid spot light: {error}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SpawnSpotLight(spawn))
                    .map_err(|error| error.to_string())?;
                serde_json::to_value(res).map_err(|error| error.to_string())
            }
            "scene.set_spot_light" => {
                let update: SetSpotLightArgs = serde_json::from_value(params)
                    .map_err(|error| format!("invalid spot light: {error}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SetSpotLight(update))
                    .map_err(|error| error.to_string())?;
                serde_json::to_value(res).map_err(|error| error.to_string())
            }
            "scene.update" => {
                let upd: UpdateEntityArgs = serde_json::from_value(params)
                    .map_err(|e| format!("invalid update args: {e}"))?;
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(material) = &upd.material {
                    material
                        .check(&app.world, upd.id)
                        .map_err(|error| error.to_string())?;
                    crate::scene_assets::wait_for_loaded_assets(
                        &mut app.world,
                        &material.image_paths(),
                    )?;
                }
                let res = apply_scene_command(&mut app.world, SceneCommand::UpdateEntity(upd))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "scene.set_shadow_markers" => {
                let args: ShadowMarkerArgs = serde_json::from_value(params)
                    .map_err(|error| format!("invalid shadow marker arguments: {error}"))?;
                let patch: ShadowMarkerPatch =
                    parse_settings_patch(Value::Object(args.patch), "shadow marker")?;
                let command = SceneCommand::SetShadowMarkers { id: args.id, patch };
                let result = apply_scene_command(&mut app.world, command)
                    .map_err(|error| error.to_string())?;
                serde_json::to_value(result).map_err(|error| error.to_string())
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
            #[cfg(not(target_arch = "wasm32"))]
            "assets.inspect" => {
                let path = params
                    .get("path")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing string field 'path'".to_owned())?;
                let report = self
                    .project
                    .inspect_model(path)
                    .map_err(|error| error.to_string())?;
                serde_json::to_value(report).map_err(|error| error.to_string())
            }
            "scene.export" => {
                let doc = export_scene(&app.world).map_err(|error| error.to_string())?;
                serde_json::to_value(doc).map_err(|e| e.to_string())
            }
            "scene.load" => {
                let path = params
                    .get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing string field 'path'".to_string())?;
                // Check the path before Phi uses it, so that a client cannot test for files outside.
                let project_path = ProjectPath::new(path).map_err(|e| e.to_string())?;
                let document = self
                    .project
                    .read_scene(&project_path)
                    .map_err(|e| e.to_string())?;
                let textures = phi_scene::RenderTextures::default();
                let textures = app
                    .world
                    .get_resource::<phi_scene::RenderTextures>()
                    .unwrap_or(&textures);
                document
                    .validate_texture_cameras(textures)
                    .map_err(|error| format!("cannot load scene {path}: {error}"))?;
                document
                    .validate_texture_links(textures)
                    .map_err(|error| format!("cannot load scene {path}: {error}"))?;
                document
                    .check_prefabs(
                        app.world
                            .get_resource::<phi_scene::PrefabLibrary>()
                            .unwrap_or(&phi_scene::PrefabLibrary::default()),
                        app.world
                            .get_resource::<phi_scene::CollisionLayerNames>()
                            .unwrap_or(&phi_scene::CollisionLayerNames::default()),
                        textures,
                    )
                    .map_err(|error| format!("cannot load scene {path}: {error}"))?;
                document
                    .validate_view_layers(phi_scene::view_layer_names(&app.world))
                    .map_err(|error| format!("cannot load scene {path}: {error}"))?;
                #[cfg(not(target_arch = "wasm32"))]
                crate::scene_assets::wait_for_scene_assets(&mut app.world, &document)?;
                let entities = load_scene_into_world(&mut app.world, &document)
                    .map_err(|error| format!("cannot load scene {path}: {error}"))?;
                app.world
                    .insert_resource(phi_scene::SceneSourcePath(path.to_owned()));
                Ok(json!({ "loaded_entities": entities.len(), "path": path }))
            }
            "render.post_process" => {
                let patch: PostProcessPatch =
                    serde_json::from_value(params).map_err(|e| format!("invalid patch: {e}"))?;
                let res = apply_scene_command(&mut app.world, SceneCommand::SetPostProcess(patch))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "render.environment" => {
                let patch: EnvironmentPatch = serde_json::from_value(object_params(params))
                    .map_err(|e| format!("invalid environment: {e}"))?;
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let paths: Vec<_> = patch
                        .sky
                        .iter()
                        .flat_map(|sky| sky.asset_paths())
                        .chain(
                            patch
                                .sky_light_file
                                .iter()
                                .flatten()
                                .flat_map(|file| file.asset_paths()),
                        )
                        .collect();
                    crate::scene_assets::wait_for_loaded_assets(&mut app.world, &paths)?;
                }
                let res = apply_scene_command(&mut app.world, SceneCommand::SetEnvironment(patch))
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "render.set_display" => {
                let patch: DisplaySettingsPatch = parse_settings_patch(params, "display")?;
                let display = app.world.resource_or_default::<DisplayControl>();
                display
                    .apply(&patch.into(), Confirm::NotNeeded)
                    .map_err(|error| error.to_string())?;
                serde_json::to_value(display.current().settings).map_err(|e| e.to_string())
            }
            "render.set_graphics" => {
                let patch: GraphicsPatch = parse_settings_patch(params, "graphics")?;
                let settings = app.world.resource_or_default::<GraphicsSettings>();
                patch.apply(settings);
                let settings = *settings;
                serde_json::to_value(GraphicsStatus::new(&app.world, settings))
                    .map_err(|error| error.to_string())
            }
            "render.graphics" => {
                if !object_params(params)
                    .as_object()
                    .is_some_and(serde_json::Map::is_empty)
                {
                    return Err("render.graphics expects no parameters".to_owned());
                }
                let settings = app
                    .world
                    .get_resource::<GraphicsSettings>()
                    .copied()
                    .unwrap_or_default();
                serde_json::to_value(GraphicsStatus::new(&app.world, settings))
                    .map_err(|error| error.to_string())
            }
            "render.level" => {
                let args: RenderLevelArgs = serde_json::from_value(object_params(params))
                    .map_err(|error| format!("invalid render level: {error}"))?;
                self.render_level(app, args)
            }
            "render.textures" => self.render_textures(app),
            "render.stats" => {
                if !object_params(params)
                    .as_object()
                    .is_some_and(serde_json::Map::is_empty)
                {
                    return Err("render.stats expects no parameters".to_owned());
                }
                self.render_stats(app)
            }
            "render.capture" => self.capture(app, params),
            "playtest.input" => {
                let mouse_delta = params
                    .get("mouse_delta")
                    .map(|value| {
                        serde_json::from_value::<[f32; 2]>(value.clone())
                            .map(Vec2::from_array)
                            .map_err(|error| format!("invalid mouse_delta: {error}"))
                    })
                    .transpose()?;
                if mouse_delta.is_some_and(|delta| !delta.is_finite()) {
                    return Err("invalid mouse_delta: expected two finite pixels".to_owned());
                }
                let input = app.world.resource_or_default::<InputState>();
                if params
                    .get("clear")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
                {
                    input.clear_synthetic();
                }
                if let Some(actions) = params.get("actions").and_then(|v| v.as_object()) {
                    for (name, val) in actions {
                        if let Some(b) = val.as_bool() {
                            input.set_synthetic_action(name.clone(), b);
                        }
                    }
                }
                if let Some(axes) = params.get("axes").and_then(|v| v.as_object()) {
                    for (name, val) in axes {
                        if let Some(num) = val.as_f64() {
                            input.set_synthetic_axis(name.clone(), num as f32);
                        }
                    }
                }
                if let Some(delta) = mouse_delta {
                    input.add_synthetic_mouse_motion(delta);
                }
                Ok(json!({ "input": InputSnapshot::of(&app.world, InputPhase::Frame) }))
            }
            "playtest.step" => {
                let count = params.get("count").and_then(Value::as_f64).unwrap_or(1.0) as u32;
                let dt = params
                    .get("dt")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0 / 60.0) as f32;
                phi_asset::step_frames_after_held_loads(app, count, dt).map_err(|error| {
                    format!(
                        "playtest.step waits for the held asset loads before each frame: {error}"
                    )
                })?;
                let time = app
                    .world
                    .get_resource::<Time>()
                    .copied()
                    .unwrap_or_default();
                Ok(json!({
                    "stepped": count,
                    "frame": time.frame,
                    "elapsed_seconds": time.elapsed,
                    "entity_count": app.world.entity_count(),
                }))
            }
            _ => Err(format!("unknown RPC method: {method}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_core::App;
    use phi_render::{DisplayChange, DisplayControl, DisplaySettings, FrameLimit, WindowMode};
    use serde_json::json;

    use super::RpcDispatcher;
    use crate::project_folder::ProjectFolder;

    fn dispatcher() -> RpcDispatcher {
        // These tests save no capture.
        RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()))
    }

    #[test]
    fn render_stats_reports_the_active_level_and_adapter() {
        use phi_render::{RenderInfo, RenderLevel};
        let mut app = App::new();
        app.world.insert_resource(RenderInfo {
            level: RenderLevel::Full,
            adapter: "Test GPU".to_owned(),
        });
        let result = dispatcher()
            .dispatch(&mut app, "render.stats", json!({}))
            .expect("render.stats returns the active renderer statistics");
        assert_eq!(result["level"], "full");
        assert_eq!(result["adapter"], "Test GPU");
    }

    #[test]
    fn render_stats_accepts_no_parameters() {
        use phi_render::{RenderInfo, RenderLevel};
        let mut app = App::new();
        app.world.insert_resource(RenderInfo {
            level: RenderLevel::Full,
            adapter: "Test GPU".to_owned(),
        });
        let mut rpc = dispatcher();
        assert!(rpc.dispatch(&mut app, "render.stats", json!(null)).is_ok());
        assert!(rpc.dispatch(&mut app, "render.stats", json!({})).is_ok());
        for params in [json!({"extra": true}), json!([]), json!(1)] {
            assert!(
                rpc.dispatch(&mut app, "render.stats", params.clone())
                    .is_err(),
                "render.stats accepted invalid params {params}"
            );
        }
    }

    #[test]
    fn render_stats_returns_the_same_stats_resource_that_the_game_displays() {
        use phi_render::{FrameStats, RenderInfo, RenderLevel};
        let mut app = App::new();
        let info = RenderInfo {
            level: RenderLevel::Standard,
            adapter: "Test GPU".to_owned(),
        };
        app.world.insert_resource(info.clone());
        let mut stats = FrameStats::new(info);
        stats.record_timing(
            std::time::Duration::from_millis(20),
            std::time::Duration::from_millis(8),
        );
        app.world.insert_resource(stats.clone());
        let result = dispatcher()
            .dispatch(&mut app, "render.stats", json!({}))
            .expect("the active stats");
        assert_eq!(result, serde_json::to_value(stats).expect("stats JSON"));
    }

    #[test]
    fn capture_retries_after_loss_and_drops_a_lost_replacement() {
        use phi_render::{with_current_frame, RenderPreference};
        use phi_render_wgpu::RenderError;

        use super::CaptureError;

        let mut app = App::new();
        let mut dispatcher = dispatcher();
        let mut attempts = 0;
        let png = dispatcher
            .capture_png(RenderPreference::Auto, |renderer| {
                attempts += 1;
                if attempts == 1 {
                    return Err(CaptureError::Gpu(RenderError::DeviceLost(
                        "device reset".to_string(),
                    )));
                }
                with_current_frame(&mut app.world, |frame, fonts| {
                    renderer.render_to_png_bytes(frame, fonts)
                })
            })
            .expect("the replacement renderer captures a PNG");
        assert_eq!(attempts, 2);
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));

        let mut attempts = 0;
        let error = dispatcher
            .capture_png::<Vec<u8>>(RenderPreference::Auto, |_| {
                attempts += 1;
                Err(CaptureError::Gpu(RenderError::DeviceLost(
                    "second reset".to_string(),
                )))
            })
            .expect_err("a capture can only retry once");
        assert_eq!(attempts, 2);
        assert!(error.contains("second reset"), "{error}");
        assert!(dispatcher.renderer.is_none(), "a lost renderer was cached");
    }

    #[test]
    fn capture_discards_a_renderer_after_a_fatal_device_error() {
        use phi_render::{with_current_frame, RenderPreference};
        use phi_render_wgpu::RenderError;

        let mut app = App::new();
        let mut dispatcher = dispatcher();
        for failure in [
            RenderError::GpuValidation("validation failure".to_string()),
            RenderError::GpuInternal("internal failure".to_string()),
            RenderError::GpuOutOfMemory("out of memory".to_string()),
        ] {
            let message = failure.to_string();
            let mut failure = Some(failure);
            let error = dispatcher
                .capture_png::<Vec<u8>>(RenderPreference::Auto, |_| {
                    Err(failure
                        .take()
                        .expect("a fatal error must not retry the frame")
                        .into())
                })
                .expect_err("the failed frame returns its original error");
            assert_eq!(error, message);
            assert!(
                dispatcher.renderer.is_none(),
                "cached renderer after {message}"
            );

            let png = dispatcher
                .capture_png(RenderPreference::Auto, |renderer| {
                    with_current_frame(&mut app.world, |frame, fonts| {
                        renderer.render_to_png_bytes(frame, fonts)
                    })
                })
                .expect("the next frame draws with a replacement");
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        }
    }

    #[test]
    fn render_level_reports_the_active_level_and_adapter() {
        use phi_render::{RenderInfo, RenderLevel};
        let mut app = App::new();
        app.world.insert_resource(RenderInfo {
            level: RenderLevel::Full,
            adapter: "Test GPU".to_string(),
        });
        let result = dispatcher()
            .dispatch(&mut app, "render.level", json!({}))
            .unwrap();
        assert_eq!(result["level"], "full");
        assert_eq!(result["adapter"], "Test GPU");
    }

    #[test]
    fn render_level_can_request_basic_for_the_window() {
        use phi_render::{RenderInfo, RenderLevel, RenderPreference, RenderSettings};
        let mut app = App::new();
        app.world.insert_resource(RenderInfo {
            level: RenderLevel::Full,
            adapter: "Test GPU".to_owned(),
        });
        let result = dispatcher()
            .dispatch(&mut app, "render.level", json!({"level": "basic"}))
            .expect("the window can request Basic");
        assert_eq!(result["requested"], "basic");
        assert_eq!(
            app.world.get_resource::<RenderSettings>().unwrap().level,
            RenderPreference::Basic
        );
    }

    #[test]
    fn render_level_can_start_a_headless_basic_renderer() {
        let mut app = App::new();
        let mut dispatcher = dispatcher();
        let result = dispatcher
            .dispatch(&mut app, "render.level", json!({"level": "basic"}))
            .expect("Basic needs no GPU adapter");
        assert_eq!(result["level"], "basic");
        assert_eq!(result["adapter"], "CPU");
        let stats = dispatcher
            .dispatch(&mut app, "render.stats", json!({}))
            .expect("Basic stats");
        assert_eq!(stats["level"], "basic");
        assert_eq!(stats["pipelines_made_during_play"], 0);
    }

    #[test]
    fn render_level_requests_a_lower_level() {
        use phi_render::{RenderInfo, RenderLevel, RenderPreference, RenderSettings};
        let mut app = App::new();
        app.world.insert_resource(RenderInfo {
            level: RenderLevel::Full,
            adapter: "Test GPU".to_string(),
        });
        let result = dispatcher()
            .dispatch(&mut app, "render.level", json!({"level": "standard"}))
            .unwrap();
        assert_eq!(result["requested"], "standard");
        assert_eq!(
            app.world.get_resource::<RenderSettings>().unwrap().level,
            RenderPreference::Standard
        );
    }

    #[test]
    fn rpc_changes_the_scene_tonemap_without_changing_other_settings() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let mut before =
            rpc.dispatch(&mut app, "engine.state", json!({})).unwrap()["post_process"].clone();
        assert_eq!(before["tonemap"], "aces");
        rpc.dispatch(
            &mut app,
            "render.post_process",
            json!({"tonemap":"pbr_neutral"}),
        )
        .unwrap();
        before["tonemap"] = json!("pbr_neutral");
        assert_eq!(
            rpc.dispatch(&mut app, "engine.state", json!({})).unwrap()["post_process"],
            before
        );
        let error = rpc
            .dispatch(
                &mut app,
                "render.post_process",
                json!({"tonemap":"invalid","exposure":2.0}),
            )
            .unwrap_err();
        assert!(
            error.contains("tonemap") || error.contains("invalid"),
            "{error}"
        );
        assert_eq!(
            rpc.dispatch(&mut app, "engine.state", json!({})).unwrap()["post_process"],
            before
        );
    }

    #[test]
    fn rpc_spawns_and_changes_a_spot_light() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let mut light = json!({
            "color": {"r": 1.0, "g": 0.5, "b": 0.25, "a": 1.0},
            "intensity": 8.0, "range": 6.0,
            "inner_angle": 0.25, "outer_angle": 0.5, "shadows": false,
            "shadow_depth_bias": 0.02_f32, "shadow_normal_bias": 1.8_f32
        });
        let result = rpc
            .dispatch(
                &mut app,
                "scene.spawn_spot_light",
                json!({
                    "name": "Lamp", "position": [0.0, 3.0, 0.0],
                    "rotation": [-std::f32::consts::FRAC_PI_2, 0.0, 0.0], "light": light
                }),
            )
            .unwrap();
        let id = result["id"].as_u64().unwrap();
        light["range"] = json!(8.0);
        light["shadow_depth_bias"] = json!(0.125);
        light["shadow_normal_bias"] = json!(0.75);
        rpc.dispatch(
            &mut app,
            "scene.set_spot_light",
            json!({"id": id, "light": light}),
        )
        .unwrap();

        let list = rpc.dispatch(&mut app, "scene.list", json!({})).unwrap();
        assert_eq!(list["entities"][0]["spot_light"], light);
        assert_eq!(
            list["entities"][0]["transform3d"]["position"],
            json!([0.0, 3.0, 0.0])
        );
    }

    #[test]
    fn graphics_settings_can_be_changed_and_read_while_the_game_runs() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let before = rpc
            .dispatch(&mut app, "render.graphics", json!({}))
            .unwrap();
        assert_eq!(before["fxaa"], false);
        assert_eq!(before["msaa"], 4);

        let changed = rpc
            .dispatch(&mut app, "render.set_graphics", json!({ "fxaa": true }))
            .unwrap();
        assert_eq!(changed["fxaa"], true);
        assert_eq!(changed["msaa"], 4);
        assert_eq!(
            rpc.dispatch(&mut app, "render.graphics", json!({}))
                .unwrap(),
            changed
        );

        let error = rpc
            .dispatch(
                &mut app,
                "render.set_graphics",
                json!({ "fxaa": false, "msaa": 2 }),
            )
            .unwrap_err();
        assert!(error.contains("msaa must be 1 or 4"), "{error}");
        assert_eq!(
            rpc.dispatch(&mut app, "render.graphics", json!({}))
                .unwrap(),
            changed
        );
    }

    #[test]
    fn rpc_bounds_spot_angles_when_spawning_and_updating() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let mut light = json!({
            "color": {"r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0},
            "intensity": 8.0, "range": 6.0,
            "inner_angle": 0.6, "outer_angle": 0.4, "shadows": false
        });
        let result = rpc
            .dispatch(&mut app, "scene.spawn_spot_light", json!({"light": light}))
            .unwrap();
        let id = result["id"].as_u64().unwrap();
        let list = rpc.dispatch(&mut app, "scene.list", json!({})).unwrap();
        let spot = &list["entities"][0]["spot_light"];
        assert_eq!(spot["inner_angle"], spot["outer_angle"]);
        light["inner_angle"] = json!(-0.1);
        light["outer_angle"] = json!(-0.2);
        rpc.dispatch(
            &mut app,
            "scene.set_spot_light",
            json!({"id": id, "light": light}),
        )
        .unwrap();
        let list = rpc.dispatch(&mut app, "scene.list", json!({})).unwrap();
        let spot = &list["entities"][0]["spot_light"];
        assert_eq!(spot["inner_angle"], 0.0);
        assert_eq!(spot["outer_angle"], 0.0);
    }

    #[test]
    fn malformed_graphics_updates_leave_all_settings_unchanged() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let before = rpc
            .dispatch(&mut app, "render.set_graphics", json!({ "fxaa": true }))
            .unwrap();

        for patch in [
            json!({ "fxaa": false, "msaa": null }),
            json!([1, false, "low", 0, 0, 0, "off"]),
        ] {
            let error = rpc
                .dispatch(&mut app, "render.set_graphics", patch.clone())
                .expect_err("a malformed patch must be rejected");
            assert!(error.contains("graphics"), "{error}");
            assert_eq!(
                rpc.dispatch(&mut app, "render.graphics", json!({}))
                    .unwrap(),
                before,
                "patch {patch} changed the settings"
            );
        }
    }

    #[test]
    fn rpc_can_disable_the_vignette_without_changing_other_settings() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        let mut before =
            rpc.dispatch(&mut app, "engine.state", json!({})).unwrap()["post_process"].clone();
        assert!((before["vignette"].as_f64().unwrap() - 0.14).abs() < 1e-6);
        rpc.dispatch(&mut app, "render.post_process", json!({"vignette":0.0}))
            .unwrap();
        before["vignette"] = json!(0.0);
        assert_eq!(
            rpc.dispatch(&mut app, "engine.state", json!({})).unwrap()["post_process"],
            before
        );
    }

    #[test]
    fn set_display_changes_the_display_settings_of_the_running_game() {
        let mut app = App::new();
        app.world.insert_resource(DisplayControl::default());

        let result = dispatcher()
            .dispatch(
                &mut app,
                "render.set_display",
                json!({ "vsync": false, "frame_limit": 120 }),
            )
            .unwrap();

        let settings = DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::try_from(120).unwrap(),
            ..DisplaySettings::default()
        };
        let display = app.world.get_resource::<DisplayControl>().unwrap();
        assert_eq!(display.current().settings, settings);
        assert_eq!(result, serde_json::to_value(settings).unwrap());
    }

    #[test]
    fn set_display_changes_the_window_mode() {
        let mut app = App::new();

        dispatcher()
            .dispatch(
                &mut app,
                "render.set_display",
                json!({ "window_mode": "borderless" }),
            )
            .unwrap();

        let display = app.world.get_resource::<DisplayControl>().unwrap();
        assert_eq!(
            display.current().settings.window_mode,
            WindowMode::Borderless
        );
        assert_eq!(display.change(), DisplayChange::Kept);
    }

    #[test]
    fn set_display_refuses_a_window_mode_that_the_target_does_not_have() {
        let mut app = App::new();
        app.world
            .resource_or_default::<DisplayControl>()
            .remove_fullscreen();

        let error = dispatcher()
            .dispatch(
                &mut app,
                "render.set_display",
                json!({ "window_mode": "fullscreen" }),
            )
            .unwrap_err();

        assert!(error.contains("windowed, borderless"), "{error}");
    }

    #[test]
    fn display_patch_rejects_null_fields_and_positional_parameters() {
        let mut app = App::new();
        let mut rpc = dispatcher();
        for patch in [json!({"vsync": null}), json!([true, 0, "windowed"])] {
            assert!(rpc.dispatch(&mut app, "render.set_display", patch).is_err());
        }
    }

    #[test]
    fn set_display_refuses_an_unknown_setting() {
        let mut app = App::new();

        let error = dispatcher()
            .dispatch(&mut app, "render.set_display", json!({ "vsnyc": false }))
            .unwrap_err();

        assert!(error.contains("vsnyc"), "{error}");
    }
}
