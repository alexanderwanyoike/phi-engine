use phi_core::App;
use phi_render::{
    headless_capture_size, with_current_frame, RenderLevel, RenderPreference, RenderSettings,
};
use phi_render_wgpu::RenderedPng;
use phi_scene::{RenderTextureId, RenderTextures};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{object_params, RpcDispatcher};
use crate::capture_renderer::CaptureError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureArgs {
    file_name: Option<String>,
    render_texture: Option<String>,
}

fn render_texture_id(app: &App, name: &str) -> Result<RenderTextureId, String> {
    let empty = RenderTextures::default();
    let textures = app.world.get_resource::<RenderTextures>().unwrap_or(&empty);
    textures.get(name).map(|(id, _)| id).ok_or_else(|| {
        let known: Vec<_> = textures.iter().map(|(_, name, _)| name).collect();
        format!("unknown render texture {name:?}. Known names: {known:?}")
    })
}

impl RpcDispatcher {
    pub(super) fn capture(&mut self, app: &mut App, params: Value) -> Result<Value, String> {
        let params = object_params(params);
        let args: CaptureArgs =
            serde_json::from_value(params).map_err(|e| format!("invalid capture args: {e}"))?;
        let target = args
            .render_texture
            .as_deref()
            .map(|name| render_texture_id(app, name))
            .transpose()?;
        let mut preference = app.world.resource_or_default::<RenderSettings>().level;
        let window_level = self.window_render_info(app).map(|info| info.level);
        if let Some(level) = window_level {
            if target.is_some() || level == RenderLevel::Basic {
                preference = match level {
                    RenderLevel::Full => RenderPreference::Full,
                    RenderLevel::Standard => RenderPreference::Standard,
                    RenderLevel::Basic => RenderPreference::Basic,
                };
            }
        }
        if target.is_some() && preference == RenderPreference::Basic {
            return Err(CaptureError::BasicTexture.to_string());
        }
        let file_name = match (args.file_name, args.render_texture.as_deref()) {
            (Some(file), _) => file,
            (None, None) => "viewport.png".to_owned(),
            (None, Some(name)) if name.eq_ignore_ascii_case("viewport") => {
                return Err(format!(
                    "Give file_name for texture {name:?}. The main view uses viewport.png."
                ));
            }
            (None, Some(name)) => format!("{name}.png"),
        };
        let output = if target.is_some() {
            self.texture_output_size(app)
        } else {
            headless_capture_size(self.capture_width, self.capture_height)
        };
        let png = self.capture_png(preference, |renderer| {
            with_current_frame(&mut app.world, |frame, fonts| {
                if let Some(target) = target {
                    renderer.render_texture_to_png_bytes(frame, fonts, target, output)
                } else {
                    renderer.resize(output)?;
                    let (width, height) = renderer.dimensions();
                    Ok(RenderedPng {
                        width,
                        height,
                        bytes: renderer.render_to_png_bytes(frame, fonts)?,
                    })
                }
            })
        })?;
        let renderer = self.ensure_renderer(preference)?;
        if window_level.is_none() {
            app.world.insert_resource(renderer.info());
            app.world.insert_resource(renderer.frame_stats());
            self.owns_render_info = true;
        }
        let out_path = self
            .project
            .save_capture(&file_name, &png.bytes)
            .map_err(|e| e.to_string())?;
        let mut result = json!({
            "saved_path": out_path,
            "width": png.width,
            "height": png.height,
            "entity_count": app.world.entity_count(),
        });
        if let Some(name) = args.render_texture {
            result["render_texture"] = json!(name);
        }
        Ok(result)
    }
}
