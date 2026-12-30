use phi_core::App;
use phi_render::{
    headless_capture_size, FrameDesc, FrameStats, RenderLevel, RenderSettings, TextureCameraKind,
    ViewCamera, ViewSkip,
};
use phi_ui::UiViewport;
use serde_json::{json, Value};

use super::RpcDispatcher;

impl RpcDispatcher {
    pub(super) fn texture_output_size(&self, app: &App) -> (u32, u32) {
        self.window_render_info(app)
            .and_then(|_| app.world.get_resource::<UiViewport>())
            .filter(|viewport| viewport.width > 0 && viewport.height > 0)
            .map(|viewport| (viewport.width, viewport.height))
            .unwrap_or_else(|| headless_capture_size(self.capture_width, self.capture_height))
    }

    pub(super) fn render_textures(&mut self, app: &mut App) -> Result<Value, String> {
        let output = self.texture_output_size(app);
        let preference = app.world.resource_or_default::<RenderSettings>().level;
        let level = self.render_info(app, preference)?.level;
        let max = app
            .world
            .get_resource::<FrameStats>()
            .and_then(|stats| stats.max_texture_size)
            .unwrap_or(u32::MAX);
        let frame = FrameDesc::extract(&app.world);
        let textures: Vec<_> = frame
            .render_textures
            .iter()
            .map(|texture| {
                let (width, height) = texture.size_within(output, max);
                let aspect = width as f32 / height as f32;
                let views = frame
                    .views
                    .iter()
                    .filter(|view| view.target == texture.id)
                    .map(|view| {
                        let (kind, reason) = match view.camera {
                            ViewCamera::TwoD(_) => (TextureCameraKind::TwoD, None),
                            ViewCamera::ThreeD(camera) => (
                                TextureCameraKind::ThreeD,
                                camera.projection(aspect).err().map(ViewSkip::from),
                            ),
                        };
                        (view.order, view.entity, kind, reason)
                    });
                let skipped = frame
                    .skipped_views
                    .iter()
                    .filter(|view| view.target == texture.id)
                    .map(|view| (view.order, view.entity, view.kind, Some(view.reason)));
                let mut ordered: Vec<_> = views.chain(skipped).collect();
                ordered.sort_by_key(|(order, entity, ..)| (*order, entity.to_u64()));
                let drawn = level != RenderLevel::Basic
                    && ordered.iter().any(|(_, _, _, reason)| reason.is_none());
                let cameras: Vec<_> = ordered
                    .into_iter()
                    .map(|(order, entity, kind, reason)| {
                        let kind = match kind {
                            TextureCameraKind::TwoD => "2d",
                            TextureCameraKind::ThreeD => "3d",
                        };
                        json!({
                            "id": entity.to_u64(),
                            "name": frame.texture_entity_names.get(&entity),
                            "order": order,
                            "kind": kind,
                            "active": reason != Some(ViewSkip::Inactive),
                            "state": camera_state(reason, level),
                        })
                    })
                    .collect();
                json!({
                    "name": texture.name,
                    "width": width,
                    "height": height,
                    "drawn": drawn,
                    "cameras": cameras,
                })
            })
            .collect();
        Ok(json!({ "level": level, "textures": textures }))
    }
}

fn camera_state(reason: Option<ViewSkip>, level: RenderLevel) -> &'static str {
    match reason {
        Some(ViewSkip::Inactive) => "inactive",
        Some(ViewSkip::MissingTransform2D | ViewSkip::MissingTransform3D) => "missing_transform",
        Some(ViewSkip::InvalidAxes) => "invalid_axes",
        Some(ViewSkip::InvalidPlane | ViewSkip::CameraSide | ViewSkip::OutsideFrustum) => {
            "bad_clip_plane"
        }
        Some(
            ViewSkip::InvalidProjection
            | ViewSkip::ClipDistances
            | ViewSkip::FieldOfView
            | ViewSkip::HalfHeight,
        ) => "bad_projection",
        None if level == RenderLevel::Basic => "unsupported",
        None => "drawing",
    }
}
