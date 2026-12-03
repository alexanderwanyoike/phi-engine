use glyphon::{
    Cache, Color, Resolution, SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use phi_ui::{UiColor, UiDrawList, UiFonts, UiLayout};

use crate::ui_text_error::UiTextError;

pub(crate) type TextRenderError = glyphon::RenderError;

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
        Self {
            atlas: TextAtlas::new(device, queue, &cache, output_format),
            viewport: Viewport::new(device, &cache),
            swash: SwashCache::new(),
            renderers: Vec::new(),
            ready: Vec::new(),
        }
    }

    /// Shapes and uploads the glyphs of each layer. A layer whose glyphs do not fit in the
    /// atlas draws no text, and the other layers still draw. A text area that has no shaped
    /// text in the layout does not draw, and the other text areas still draw.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        draw_list: &UiDrawList,
        fonts: &mut UiFonts,
        layout: &UiLayout,
        (width, height): (u32, u32),
    ) -> Result<(), UiTextError> {
        self.viewport.update(queue, Resolution { width, height });
        while self.renderers.len() < draw_list.layers.len() {
            let renderer = TextRenderer::new(
                &mut self.atlas,
                device,
                wgpu::MultisampleState::default(),
                None,
            );
            self.renderers.push(renderer);
        }
        let bounds = TextBounds {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };
        let mut result = Ok(());
        for (layer, renderer) in draw_list.layers.iter().zip(&mut self.renderers) {
            let mut areas = Vec::with_capacity(layer.texts.len());
            for text in &layer.texts {
                match layout.text(text.element) {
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
    ) -> Result<(), TextRenderError> {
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

/// `glyphon` takes sRGB bytes, and changes them to linear values for the sRGB output.
fn glyph_color(color: UiColor) -> Color {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgba(byte(color.r), byte(color.g), byte(color.b), byte(color.a))
}
