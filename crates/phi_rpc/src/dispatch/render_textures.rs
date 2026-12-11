use phi_core::App;
use phi_render::{headless_capture_size, FrameDesc, RenderLevel, RenderSettings, ViewCamera};
use phi_ui::UiViewport;
use serde_json::{json, Value};

use super::RpcDispatcher;

impl RpcDispatcher {
    pub(super) fn texture_output_size(&self, app: &App) -> (u32, u32) {
        let size = if self.owns_render_info {
            None
        } else {
            app.world
                .get_resource::<phi_render::RenderInfo>()
                .and_then(|_| app.world.get_resource::<UiViewport>())
                .map(|viewport| (viewport.width, viewport.height))
        };
        let (width, height) = size.unwrap_or((self.capture_width, self.capture_height));
        headless_capture_size(width, height)
    }

    pub(super) fn render_textures(&mut self, app: &mut App) -> Result<Value, String> {
        let output = self.texture_output_size(app);
        let preference = app.world.resource_or_default::<RenderSettings>().level;
        let level = self.render_info(app, preference)?.level;
        let frame = FrameDesc::extract(&app.world);
        let textures: Vec<_> = frame
            .render_textures
            .iter()
            .map(|texture| {
                let (width, height) = texture.pixel_size(output);
                let aspect = width as f32 / height as f32;
                let cameras: Vec<_> = frame
                    .views
                    .iter()
                    .filter(|view| view.target == texture.id)
                    .filter_map(|view| {
                        let kind = match view.camera {
                            ViewCamera::TwoD(_) => "2d",
                            ViewCamera::ThreeD(camera) if camera.projection(aspect).is_ok() => "3d",
                            ViewCamera::ThreeD(_) => return None,
                        };
                        Some(json!({
                            "id": view.entity.to_u64(),
                            "name": frame.texture_entity_names.get(&view.entity),
                            "order": view.order,
                            "kind": kind,
                        }))
                    })
                    .collect();
                json!({
                    "name": texture.name,
                    "width": width,
                    "height": height,
                    "drawn": level != RenderLevel::Basic && !cameras.is_empty(),
                    "cameras": cameras,
                })
            })
            .collect();
        Ok(json!({ "level": level, "textures": textures }))
    }
}
