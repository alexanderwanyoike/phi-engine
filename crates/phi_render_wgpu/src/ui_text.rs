use std::sync::Arc;

use glyphon::cosmic_text::Buffer;
use glyphon::{
    Cache, Color, Resolution, SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use phi_ui::{ElementId, UiColor, UiFonts};

use crate::ui_text_error::UiTextError;
use phi_render::UiFrameDesc;

struct CachedTextEntry {
    layer: usize,
    element: ElementId,
    rect_bits: [u32; 4],
    color_bits: [u32; 4],
    /// Keeps the shaped buffer alive so `Arc::ptr_eq` cannot hit address reuse (ABA).
    buffer: Arc<Buffer>,
}

struct CachedTextFrame {
    size: (u32, u32),
    layer_count: usize,
    entries: Vec<CachedTextEntry>,
}

impl CachedTextFrame {
    fn matches(&self, ui: &UiFrameDesc, size: (u32, u32)) -> bool {
        if self.size != size {
            return false;
        }
        let mut layer_count = 0usize;
        let mut entry_idx = 0usize;
        for (layer_idx, (layer, texts)) in ui.layers().enumerate() {
            layer_count += 1;
            for text in &layer.texts {
                let Some(buffer) = texts.get(&text.element) else {
                    return false;
                };
                let Some(cached) = self.entries.get(entry_idx) else {
                    return false;
                };
                let rect_bits = [
                    text.rect.x.to_bits(),
                    text.rect.y.to_bits(),
                    text.rect.width.to_bits(),
                    text.rect.height.to_bits(),
                ];
                let color_bits = [
                    text.color.r.to_bits(),
                    text.color.g.to_bits(),
                    text.color.b.to_bits(),
                    text.color.a.to_bits(),
                ];
                if cached.layer != layer_idx
                    || cached.element != text.element
                    || cached.rect_bits != rect_bits
                    || cached.color_bits != color_bits
                    || !Arc::ptr_eq(&cached.buffer, buffer)
                {
                    return false;
                }
                entry_idx += 1;
            }
        }
        layer_count == self.layer_count && entry_idx == self.entries.len()
    }
}

/// Draws the text of the interface layers with `glyphon`. Each layer has its own text renderer,
/// so that the shapes of a later layer draw over the text of an earlier layer.
pub(crate) struct UiText {
    atlas: TextAtlas,
    viewport: Viewport,
    swash: SwashCache,
    renderers: Vec<TextRenderer>,
    /// The layers of this frame whose text is ready to draw.
    ready: Vec<bool>,
    cached: Option<CachedTextFrame>,
    needs_trim: bool,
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
            cached: None,
            needs_trim: false,
        }
    }

    /// Clears prepared text state when the frame has no fonts so stale text is never drawn.
    pub(crate) fn invalidate(&mut self) {
        self.ready.clear();
        self.cached = None;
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
        if self
            .cached
            .as_ref()
            .is_some_and(|cached| cached.matches(ui, (width, height)))
        {
            return Ok(());
        }

        let layer_count = ui.layers().count();
        self.ready.clear();
        self.cached = None;

        while self.renderers.len() < layer_count {
            self.renderers
                .push(new_text_renderer(&mut self.atlas, device));
        }

        let has_any_text = ui.layers().any(|(layer, _)| !layer.texts.is_empty());
        if !has_any_text {
            self.ready.resize(layer_count, false);
            self.cached = Some(CachedTextFrame {
                size: (width, height),
                layer_count,
                entries: Vec::new(),
            });
            return Ok(());
        }

        self.viewport.update(queue, Resolution { width, height });
        let bounds = TextBounds {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };
        let mut result = Ok(());
        let mut snapshot = Vec::new();
        for (layer_idx, ((layer, texts), renderer)) in
            ui.layers().zip(&mut self.renderers).enumerate()
        {
            if layer.texts.is_empty() {
                self.ready.push(false);
                continue;
            }
            let mut areas = Vec::with_capacity(layer.texts.len());
            for text in &layer.texts {
                match texts.get(&text.element) {
                    Some(buffer) => {
                        areas.push(TextArea {
                            buffer,
                            left: text.rect.x,
                            top: text.rect.y,
                            scale: 1.0,
                            bounds,
                            default_color: glyph_color(text.color),
                            custom_glyphs: &[],
                        });
                        snapshot.push(CachedTextEntry {
                            layer: layer_idx,
                            element: text.element,
                            rect_bits: [
                                text.rect.x.to_bits(),
                                text.rect.y.to_bits(),
                                text.rect.width.to_bits(),
                                text.rect.height.to_bits(),
                            ],
                            color_bits: [
                                text.color.r.to_bits(),
                                text.color.g.to_bits(),
                                text.color.b.to_bits(),
                                text.color.a.to_bits(),
                            ],
                            buffer: Arc::clone(buffer),
                        });
                    }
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
        self.needs_trim = true;
        if result.is_ok() {
            self.cached = Some(CachedTextFrame {
                size: (width, height),
                layer_count,
                entries: snapshot,
            });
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

    /// Lets the atlas remove glyphs that the latest prepared frame did not use.
    /// Skipped on cached frames so glyphs still referenced by cached renderers stay resident.
    pub(crate) fn finish_frame(&mut self) {
        if self.needs_trim {
            self.atlas.trim();
            self.needs_trim = false;
        }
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
                shapes: Vec::new(),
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
