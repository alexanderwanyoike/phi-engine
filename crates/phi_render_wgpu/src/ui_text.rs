use glyphon::{
    Cache, Color, Resolution, SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use phi_ui::{UiColor, UiFonts};

use crate::ui_text_error::UiTextError;
use phi_render::UiFrameDesc;

/// Draws the text of the interface layers with `glyphon`. Each layer has its own text renderer,
/// so that the shapes of a later layer draw over the text of an earlier layer.
pub(crate) struct UiText {
    atlas: TextAtlas,
    viewport: Viewport,
    swash: SwashCache,
    renderers: Vec<TextRenderer>,
    /// The layers of this frame whose text is ready to draw.
    ready: Vec<bool>,
}

impl UiText {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
    ) -> Self {
        let cache = Cache::new(device);
        let mut atlas = TextAtlas::new(device, queue, &cache, output_format);
        // Glyphon creates its pipeline lazily. Prime its cache before the first frame.
        let first_renderer = new_text_renderer(&mut atlas, device);
        Self {
            atlas,
            viewport: Viewport::new(device, &cache),
            swash: SwashCache::new(),
            renderers: vec![first_renderer],
            ready: Vec::new(),
        }
    }

    /// Shapes and uploads the glyphs of each layer. A layer whose glyphs do not fit in the
    /// atlas draws no text, and the other layers still draw. A text area that has no shaped
    /// text in the frame does not draw, and the other text areas still draw.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        ui: &UiFrameDesc,
        fonts: &mut UiFonts,
        (width, height): (u32, u32),
    ) -> Result<(), UiTextError> {
        self.viewport.update(queue, Resolution { width, height });
        while self.renderers.len() < ui.layers().count() {
            self.renderers
                .push(new_text_renderer(&mut self.atlas, device));
        }
        let bounds = TextBounds {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };
        let mut result = Ok(());
        for ((layer, texts), renderer) in ui.layers().zip(&mut self.renderers) {
            let mut areas = Vec::with_capacity(layer.texts.len());
            for text in &layer.texts {
                match texts.get(&text.element) {
                    Some(buffer) => areas.push(TextArea {
                        buffer,
                        left: text.rect.x,
                        top: text.rect.y,
                        scale: 1.0,
                        bounds,
                        default_color: glyph_color(text.color),
                        custom_glyphs: &[],
                    }),
                    None => result = result.and(Err(UiTextError::MissingText(text.element))),
                }
            }
            let prepared = renderer
                .prepare(
                    device,
                    queue,
                    fonts.system_mut(),
                    &mut self.atlas,
                    &self.viewport,
                    areas,
                    &mut self.swash,
                )
                .map_err(UiTextError::from);
            self.ready.push(prepared.is_ok());
            result = result.and(prepared);
        }
        result
    }

    /// Draws the text of one layer, if it is ready.
    pub(crate) fn render(
        &self,
        layer: usize,
        rpass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), glyphon::RenderError> {
        match self.renderers.get(layer) {
            Some(renderer) if self.ready.get(layer) == Some(&true) => {
                renderer.render(&self.atlas, &self.viewport, rpass)
            }
            _ => Ok(()),
        }
    }

    /// Lets the atlas remove the glyphs that this frame did not use. A text renderer keeps its
    /// glyphs until the next `prepare`, so no layer is ready until the next frame prepares it.
    pub(crate) fn finish_frame(&mut self) {
        self.atlas.trim();
        self.ready.clear();
    }
}

// Glyphon 0.12 reuses this pipeline for the atlas format, multisampling and depth state.
// Every layer uses the same warmed variant.
fn new_text_renderer(atlas: &mut TextAtlas, device: &wgpu::Device) -> TextRenderer {
    TextRenderer::new(atlas, device, wgpu::MultisampleState::default(), None)
}

/// `glyphon` takes sRGB bytes, and changes them to linear values for the sRGB output.
fn glyph_color(color: UiColor) -> Color {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgba(byte(color.r), byte(color.g), byte(color.b), byte(color.a))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use phi_ui::{DrawLayer, ElementId};

    #[test]
    fn warming_text_creates_one_pipeline_and_new_layers_reuse_it() {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps =
            crate::RenderCaps::from_adapter(adapter, Some(phi_render::RenderLevel::Standard))
                .expect("Standard capabilities");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("text_pipeline_test", &caps)),
        )
        .expect("headless GPU device");
        let live_pipelines = || device.get_internal_counters().hal.render_pipelines.read();
        assert_eq!(live_pipelines(), 0, "the new device has no render pipeline");

        let mut text = UiText::new(&device, &queue, wgpu::TextureFormat::Rgba8UnormSrgb);
        assert_eq!(live_pipelines(), 1, "warm-up creates the text pipeline");

        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers = (0..3)
            .map(|index| DrawLayer {
                layer: ElementId(index as u32),
                order: index,
                graphics: Vec::new(),
                texts: Vec::new(),
            })
            .collect();
        text.prepare(&device, &queue, &ui, &mut UiFonts::new(), (160, 100))
            .expect("text preparation");
        assert_eq!(
            text.renderers.len(),
            3,
            "two additional layers get renderers"
        );
        assert_eq!(live_pipelines(), 1, "all layers use the warmed pipeline");
    }
}
