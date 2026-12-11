use phi_core::App;
use phi_render::{with_current_frame, RenderInfo, RenderLevel, RenderPreference, RenderSettings};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{object_params, RpcDispatcher};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureArgs {
    #[serde(default = "default_capture_name")]
    file_name: String,
}

fn default_capture_name() -> String {
    "viewport.png".to_string()
}

impl RpcDispatcher {
    pub(super) fn capture(&mut self, app: &mut App, params: Value) -> Result<Value, String> {
        let params = object_params(params);
        let args: CaptureArgs =
            serde_json::from_value(params).map_err(|e| format!("invalid capture args: {e}"))?;
        let mut preference = app.world.resource_or_default::<RenderSettings>().level;
        let is_headless = self.owns_render_info || app.world.get_resource::<RenderInfo>().is_none();
        if !is_headless
            && app
                .world
                .get_resource::<RenderInfo>()
                .is_some_and(|info| info.level == RenderLevel::Basic)
        {
            preference = RenderPreference::Basic;
        }
        let png = self.capture_png(preference, |renderer| {
            with_current_frame(&mut app.world, |frame, fonts| {
                renderer.render_to_png_bytes(frame, fonts)
            })
        })?;
        let renderer = self.ensure_renderer(preference)?;
        let (width, height) = renderer.dimensions();
        if is_headless {
            app.world.insert_resource(renderer.info());
            app.world.insert_resource(renderer.frame_stats());
            self.owns_render_info = true;
        }
        let out_path = self
            .project
            .save_capture(&args.file_name, &png)
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "saved_path": out_path,
            "width": width,
            "height": height,
            "entity_count": app.world.entity_count(),
        }))
    }
}
