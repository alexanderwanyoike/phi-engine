use phi_ui::UiViewport;
use serde::Serialize;

/// The window as the scripts get it in each step. The size is in UI units.
#[derive(Debug, Serialize)]
pub struct WireViewport {
    pub width: f32,
    pub height: f32,
    /// Physical pixels for each UI unit.
    pub scale: f32,
    pub text_scale: f32,
}

impl From<&UiViewport> for WireViewport {
    fn from(viewport: &UiViewport) -> Self {
        let scale = viewport.scale();
        Self {
            width: viewport.width as f32 / scale,
            height: viewport.height as f32 / scale,
            scale,
            text_scale: viewport.text_scale,
        }
    }
}
