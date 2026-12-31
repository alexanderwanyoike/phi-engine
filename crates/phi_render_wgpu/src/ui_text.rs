use std::sync::Arc;

use glyphon::{
    Cache, Color, CustomGlyph, Resolution, SwashCache, TextArea, TextAtlas, TextBounds,
    TextRenderer, Viewport,
};
use phi_ui::{UiColor, UiFonts, UiTextArea};

use crate::engine_shaders::EngineShaders;
use crate::ui_draw_set::{UiDrawSet, UiSetLayer};
use crate::ui_outline_glyphs::{IdsUsed, OutlineGlyphs};
use crate::ui_reduced_picture::ReducedPicturePass;
use crate::ui_reduced_text::{reduced_resolution, GlyphTools, ReducedText};
use crate::ui_text_error::UiTextError;

struct PreparedText {
    size: (u32, u32),
    // A strong reference prevents a replacement buffer from reusing the same address.
    layers: Vec<Vec<(UiTextArea, Arc<glyphon::Buffer>)>>,
}

impl PreparedText {
    fn matches(&mut self, set: &UiDrawSet<'_>, size: (u32, u32)) -> bool {
        if self.size != size || self.layers.len() != set.layers.len() {
            return false;
        }
        for (old, layer) in self.layers.iter_mut().zip(&set.layers) {
            if old.len() != layer.texts.len() {
                return false;
            }
            for ((area, buffer), current) in old.iter_mut().zip(layer.texts.iter()) {
                let Some(next) = layer.buffers.get(&current.element) else {
                    return false;
                };
                if area != current {
                    return false;
                }
                if !Arc::ptr_eq(buffer, next) {
                    if !same_glyphs(buffer, next, area) {
                        return false;
                    }
                    *buffer = Arc::clone(next);
                }
            }
        }
        true
    }
}

// Layout can replace a buffer without changing any of Glyphon's drawing inputs.
fn same_glyphs(old: &glyphon::Buffer, new: &glyphon::Buffer, area: &UiTextArea) -> bool {
    let glyph_key = |glyph: &glyphon::LayoutGlyph| {
        let pixel = glyph.physical((area.rect.x, area.rect.y), 1.0);
        (
            pixel.cache_key,
            pixel.x,
            pixel.y,
            glyph.color_opt,
            glyph.metadata,
        )
    };
    let mut previous = old.layout_runs();
    for line in new.layout_runs() {
        let Some(last) = previous.next() else {
            return false;
        };
        if (line.line_top, line.line_y, line.line_height)
            != (last.line_top, last.line_y, last.line_height)
            || !line
                .glyphs
                .iter()
                .map(glyph_key)
                .eq(last.glyphs.iter().map(glyph_key))
        {
            return false;
        }
    }
    previous.next().is_none()
}

/// The divisor of the glyph images of a text area in this frame, and its outline glyphs at that
/// size.
struct AreaGlyphs {
    divisor: u32,
    outlines: Vec<CustomGlyph>,
}

/// The texts of one layer of the set, and the glyphs of each of its text areas.
struct LayerTexts<'s, 'l> {
    layer: &'s UiSetLayer<'l>,
    areas: &'s [AreaGlyphs],
}

/// Draws the text of the interface layers with `glyphon`. Each layer has its own text renderer,
/// so that the shapes of a later layer draw over the text of an earlier layer.
pub(crate) struct UiText {
    cache: Cache,
    format: wgpu::TextureFormat,
    atlas: TextAtlas,
    outlines: OutlineGlyphs,
    viewport: Viewport,
    swash: SwashCache,
    renderers: Vec<TextRenderer>,
    /// The tallest line whose glyph images keep their pixel size in the atlas.
    largest_line: f32,
    /// The reduced texts of each layer.
    reduced: Vec<ReducedText>,
    reduced_pictures: ReducedPicturePass,
    /// The layers of this frame whose text is ready to draw.
    ready: Vec<bool>,
    previous: Option<PreparedText>,
    needs_trim: bool,
    #[cfg(test)]
    preparations: usize,
    #[cfg(test)]
    trims: usize,
    #[cfg(test)]
    atlas_starts: usize,
}

impl UiText {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        cache: &Cache,
        output_format: wgpu::TextureFormat,
        shaders: &EngineShaders,
    ) -> Self {
        let mut atlas = TextAtlas::new(device, queue, cache, output_format);
        // Glyphon creates its pipeline lazily. Prime its cache before the first frame.
        let first_renderer = new_text_renderer(&mut atlas, device);
        Self {
            viewport: Viewport::new(device, cache),
            cache: cache.clone(),
            format: output_format,
            atlas,
            outlines: OutlineGlyphs::new(),
            swash: SwashCache::new(),
            renderers: vec![first_renderer],
            largest_line: device.limits().max_texture_dimension_2d as f32 / LINES_ACROSS_THE_ATLAS,
            reduced: vec![ReducedText::default()],
            reduced_pictures: ReducedPicturePass::new(device, shaders, output_format),
            ready: Vec::new(),
            previous: None,
            needs_trim: false,
            #[cfg(test)]
            preparations: 0,
            #[cfg(test)]
            trims: 0,
            #[cfg(test)]
            atlas_starts: 0,
        }
    }

    /// A new atlas and new renderers, so that the outline glyph ids can name new masks.
    fn start_atlas(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.atlas = TextAtlas::new(device, queue, &self.cache, self.format);
        let count = self.renderers.len();
        self.renderers = (0..count)
            .map(|_| new_text_renderer(&mut self.atlas, device))
            .collect();
        self.reduced = (0..count).map(|_| ReducedText::default()).collect();
        self.outlines.reset();
        #[cfg(test)]
        {
            self.atlas_starts += 1;
        }
    }

    /// The divisor and the outline glyphs of each text area of each layer of the set, in draw
    /// order. A layer whose outline glyphs need more ids than are free gives `IdsUsed`.
    fn area_glyphs(
        &mut self,
        set: &UiDrawSet<'_>,
        fonts: &mut UiFonts,
    ) -> Vec<Result<Vec<AreaGlyphs>, IdsUsed>> {
        let largest_line = self.largest_line;
        set.layers
            .iter()
            .map(|layer| {
                layer
                    .texts
                    .iter()
                    .map(|area| match layer.buffers.get(&area.element) {
                        Some(buffer) => {
                            let divisor =
                                raster_divisor(buffer.metrics().line_height, largest_line);
                            let outlines =
                                self.outlines
                                    .area(fonts.system_mut(), buffer, area, divisor)?;
                            Ok(AreaGlyphs { divisor, outlines })
                        }
                        None => Ok(AreaGlyphs {
                            divisor: 1,
                            outlines: Vec::new(),
                        }),
                    })
                    .collect()
            })
            .collect()
    }

    /// Shapes and uploads the glyphs of each layer of the set. A layer whose glyphs do not fit in
    /// the atlas, or whose outline glyphs need more ids than a new atlas has, draws no text, and
    /// the other layers still draw. A text area that has no shaped text in the frame does not
    /// draw, and the other text areas still draw. A text with lines taller than the largest line
    /// puts smaller glyph images in the atlas, and draws into a picture that `render` scales up
    /// to the size of the text.
    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        set: &UiDrawSet<'_>,
        fonts: &mut UiFonts,
        (width, height): (u32, u32),
    ) -> Result<(), UiTextError> {
        let size = (width, height);
        if self
            .previous
            .as_mut()
            .is_some_and(|last| last.matches(set, size))
        {
            return Ok(());
        }
        self.invalidate();
        self.needs_trim = true;
        let mut area_glyphs = self.area_glyphs(set, fonts);
        if area_glyphs.iter().any(Result::is_err) {
            self.start_atlas(device, queue);
            area_glyphs = self.area_glyphs(set, fonts);
        }
        let mut layers = Vec::with_capacity(set.layers.len());
        self.viewport.update(queue, Resolution { width, height });
        while self.renderers.len() < set.layers.len() {
            self.renderers
                .push(new_text_renderer(&mut self.atlas, device));
            self.reduced.push(ReducedText::default());
        }
        let mut result = Ok(());
        for (index, (layer, layer_areas)) in set.layers.iter().zip(&area_glyphs).enumerate() {
            let Ok(areas) = layer_areas else {
                self.ready.push(false);
                result = result.and(Err(UiTextError::OutlineIds));
                continue;
            };
            let mut inputs = Vec::with_capacity(layer.texts.len());
            for text in layer.texts.iter() {
                match layer.buffers.get(&text.element) {
                    Some(buffer) => inputs.push((*text, Arc::clone(buffer))),
                    None => result = result.and(Err(UiTextError::MissingText(text.element))),
                }
            }
            layers.push(inputs);
            let texts = LayerTexts { layer, areas };
            let prepared = self.prepare_layer(device, queue, fonts, index, texts, size);
            if prepared.is_err() {
                // The glyphs of the failed layer stay in use until a trim. Mark the glyphs of
                // the earlier layers again, so that only theirs stay in the atlas.
                self.atlas.trim();
                let earlier_layers = set.layers.iter().zip(&area_glyphs).enumerate();
                for (earlier, (layer, layer_areas)) in earlier_layers.take(index) {
                    if let (true, Ok(areas)) = (self.ready[earlier], layer_areas) {
                        let texts = LayerTexts { layer, areas };
                        let again = self.prepare_layer(device, queue, fonts, earlier, texts, size);
                        self.ready[earlier] = again.is_ok();
                    }
                }
            }
            self.ready.push(prepared.is_ok());
            result = result.and(prepared);
        }
        if let Err(error) = self.draw_reduced_pictures(device, queue) {
            self.invalidate();
            result = result.and(Err(error.into()));
        }
        if result.is_ok() {
            self.previous = Some(PreparedText { size, layers });
        }
        result
    }

    /// Draws the reduced texts of each ready layer into their pictures, after the last change of
    /// the atlas in this prepare.
    fn draw_reduced_pictures(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<(), glyphon::RenderError> {
        let layers = self.reduced.iter().zip(&self.ready);
        let mut texts = layers
            .filter(|(reduced, ready)| **ready && reduced.has_text())
            .map(|(reduced, _)| reduced)
            .peekable();
        if texts.peek().is_none() {
            return Ok(());
        }
        // The pictures stay for the next frames, so they do not wait for the encoder of a frame.
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("phi_ui_reduced_text"),
        });
        for reduced in texts {
            reduced.draw_pictures(&self.atlas, &mut encoder)?;
        }
        queue.submit([encoder.finish()]);
        Ok(())
    }

    /// Prepares the texts of one layer with its renderer, and the reduced texts with a
    /// renderer for each divisor.
    fn prepare_layer(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        fonts: &mut UiFonts,
        index: usize,
        LayerTexts { layer, areas }: LayerTexts<'_, '_>,
        size: (u32, u32),
    ) -> Result<(), UiTextError> {
        #[cfg(test)]
        {
            self.preparations += 1;
        }
        let mut full: Vec<TextArea> = Vec::with_capacity(layer.texts.len());
        let mut reduced: Vec<(u32, Vec<TextArea>)> = Vec::new();
        for (text, glyphs) in layer.texts.iter().zip(areas) {
            let Some(buffer) = layer.buffers.get(&text.element) else {
                continue;
            };
            let divisor = glyphs.divisor;
            let area = TextArea {
                custom_glyphs: &glyphs.outlines,
                ..text_area(buffer, text, size, divisor)
            };
            if divisor == 1 {
                full.push(area);
            } else if let Some((_, part)) = reduced.iter_mut().find(|(other, _)| *other == divisor)
            {
                part.push(area);
            } else {
                reduced.push((divisor, vec![area]));
            }
        }
        let glyph_outlines = &self.outlines;
        self.renderers[index].prepare_with_custom(
            device,
            queue,
            fonts.system_mut(),
            &mut self.atlas,
            &self.viewport,
            full,
            &mut self.swash,
            |request| glyph_outlines.rasterize(request),
        )?;
        let mut tools = GlyphTools {
            device,
            queue,
            cache: &self.cache,
            atlas: &mut self.atlas,
            fonts: fonts.system_mut(),
            swash: &mut self.swash,
            outlines: glyph_outlines,
            pictures: &self.reduced_pictures,
        };
        self.reduced[index].prepare(&mut tools, reduced, size)?;
        Ok(())
    }

    pub(crate) fn invalidate(&mut self) {
        self.previous = None;
        self.ready.clear();
        for reduced in &mut self.reduced {
            reduced.clear();
        }
    }

    /// Draws the text of one layer, if it is ready.
    pub(crate) fn render(
        &self,
        layer: usize,
        rpass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), glyphon::RenderError> {
        match self.renderers.get(layer) {
            Some(renderer) if self.ready.get(layer) == Some(&true) => {
                renderer.render(&self.atlas, &self.viewport, rpass)?;
            }
            _ => return Ok(()),
        }
        // Each renderer is one draw, so a reduced text covers the normal texts of its layer
        // where they overlap, whatever their order in the layer.
        self.reduced[layer].render(&self.reduced_pictures, rpass);
        Ok(())
    }

    // Glyphon keeps the uploaded vertices and atlas entries until the next prepare.
    pub(crate) fn finish_frame(&mut self) {
        if !std::mem::take(&mut self.needs_trim) {
            return;
        }
        #[cfg(test)]
        {
            self.trims += 1;
        }
        self.atlas.trim();
        self.outlines.trim();
    }
}

/// The largest line fits this many times across the side of a full atlas, so the atlas holds
/// at least 16 squares of it, and the glyphs of a large title fit next to the other texts.
pub(crate) const LINES_ACROSS_THE_ATLAS: f32 = 4.0;

/// The smallest whole number that divides the line height to at most the largest line.
pub(crate) fn raster_divisor(line_height: f32, largest_line: f32) -> u32 {
    (line_height / largest_line).ceil().max(1.0) as u32
}

/// The glyphon text area of a text with glyph images at the size divided by the divisor.
fn text_area<'a>(
    buffer: &'a glyphon::Buffer,
    text: &UiTextArea,
    size: (u32, u32),
    divisor: u32,
) -> TextArea<'a> {
    let scale = 1.0 / divisor as f32;
    let resolution = reduced_resolution(size, divisor);
    TextArea {
        buffer,
        left: text.rect.x * scale,
        top: text.rect.y * scale,
        scale,
        bounds: TextBounds {
            left: 0,
            top: 0,
            right: resolution.width as i32,
            bottom: resolution.height as i32,
        },
        default_color: glyph_color(text.color),
        custom_glyphs: &[],
    }
}

// Glyphon 0.12 reuses this pipeline for the atlas format, multisampling and depth state.
// Every layer uses the same warmed variant.
pub(crate) fn new_text_renderer(atlas: &mut TextAtlas, device: &wgpu::Device) -> TextRenderer {
    TextRenderer::new(atlas, device, wgpu::MultisampleState::default(), None)
}

/// `glyphon` takes sRGB bytes, and changes them to linear values for the sRGB output.
pub(crate) fn glyph_color(color: UiColor) -> Color {
    let byte = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgba(byte(color.r), byte(color.g), byte(color.b), byte(color.a))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use phi_render::UiFrameDesc;
    use phi_ui::{DrawLayer, ElementId};

    #[test]
    fn warming_text_creates_its_pipelines_and_new_layers_reuse_them() {
        let (device, queue) = device();
        let live_pipelines = || device.get_internal_counters().hal.render_pipelines.read();
        assert_eq!(live_pipelines(), 0, "the new device has no render pipeline");

        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        assert_eq!(
            live_pipelines(),
            2,
            "warm-up creates the text pipeline and the pipeline of reduced texts"
        );

        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers = (0..3)
            .map(|index| DrawLayer {
                layer: ElementId(index as u32),
                order: index,
                bloom: false,
                graphics: Vec::new(),
                texts: Vec::new(),
            })
            .collect();
        text.prepare(
            &device,
            &queue,
            &UiDrawSet::all(&ui),
            &mut UiFonts::new(),
            (160, 100),
        )
        .expect("text preparation");
        assert_eq!(
            text.renderers.len(),
            3,
            "two additional layers get renderers"
        );
        assert_eq!(live_pipelines(), 2, "all layers use the warmed pipelines");
    }

    fn device() -> (wgpu::Device, wgpu::Queue) {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps =
            crate::RenderCaps::from_adapter(adapter, Some(phi_render::RenderLevel::Standard))
                .expect("Standard capabilities");
        let (device, queue) = pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("text_pipeline_test", &caps)),
        )
        .expect("headless GPU device");
        (device, queue)
    }

    #[test]
    fn the_atlas_starts_again_when_all_outline_glyph_ids_are_used() {
        use phi_ui::{AreaOutline, SizeToken, TextProps, TextSize, UiRect, UiViewport};

        let (device, queue) = device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        text.outlines = OutlineGlyphs::with_limit(2);
        let label = ElementId(2);
        let white = UiColor::hex(0xffffff);
        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers.push(DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: Vec::new(),
            texts: vec![UiTextArea {
                emissive: 1.0,
                element: label,
                rect: UiRect::new(10.0, 10.0, 150.0, 50.0),
                color: white,
                outline: Some(AreaOutline {
                    width: 2.0,
                    color: UiColor::hex(0xff0000),
                }),
            }],
        });
        let mut show = |text: &mut UiText, content: &str| {
            let mut buffer = fonts.text_buffer(
                &TextProps {
                    emissive: 1.0,
                    font: None,
                    content: content.to_owned(),
                    size: TextSize::Token(SizeToken::Body),
                    color: white,
                    outline: None,
                },
                &UiViewport::default(),
            );
            buffer.shape_until_scroll(fonts.system_mut(), false);
            ui.texts.insert(label, Arc::new(buffer));
            let prepared = text.prepare(
                &device,
                &queue,
                &UiDrawSet::all(&ui),
                &mut fonts,
                (160, 100),
            );
            text.finish_frame();
            prepared
        };

        show(&mut text, "HO").expect("two outline glyphs take the two ids");
        assert_eq!(text.atlas_starts, 0);
        show(&mut text, "OX").expect("a new atlas gives an id to the X");
        assert_eq!(text.atlas_starts, 1);
        assert_eq!(text.ready, [true]);
        assert!(matches!(
            show(&mut text, "HOX"),
            Err(UiTextError::OutlineIds)
        ));
    }

    #[test]
    fn only_the_layer_whose_outline_glyphs_need_more_ids_than_a_new_atlas_has_draws_no_text() {
        use phi_ui::{AreaOutline, SizeToken, TextProps, TextSize, UiRect, UiViewport};

        let (device, queue) = device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        text.outlines = OutlineGlyphs::with_limit(2);
        let white = UiColor::hex(0xffffff);
        let mut ui = UiFrameDesc::default();
        for (layer, content) in [(1, "HO"), (3, "HOX")] {
            let label = ElementId(layer + 1);
            let mut buffer = fonts.text_buffer(
                &TextProps {
                    emissive: 1.0,
                    font: None,
                    content: content.to_owned(),
                    size: TextSize::Token(SizeToken::Body),
                    color: white,
                    outline: None,
                },
                &UiViewport::default(),
            );
            buffer.shape_until_scroll(fonts.system_mut(), false);
            ui.texts.insert(label, Arc::new(buffer));
            ui.draw_list.layers.push(DrawLayer {
                layer: ElementId(layer),
                order: layer as i32,
                bloom: false,
                graphics: Vec::new(),
                texts: vec![UiTextArea {
                    emissive: 1.0,
                    element: label,
                    rect: UiRect::new(10.0, 10.0, 150.0, 50.0),
                    color: white,
                    outline: Some(AreaOutline {
                        width: 2.0,
                        color: UiColor::hex(0xff0000),
                    }),
                }],
            });
        }

        let prepared = text.prepare(
            &device,
            &queue,
            &UiDrawSet::all(&ui),
            &mut fonts,
            (160, 100),
        );
        assert!(matches!(prepared, Err(UiTextError::OutlineIds)));
        assert_eq!(text.ready, [true, false]);
    }

    #[test]
    fn text_reuses_the_atlas_only_while_the_draw_input_stays_the_same() {
        use phi_ui::{SizeToken, TextProps, TextSize, UiRect, UiViewport};

        let (device, queue) = device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        let mut ui = UiFrameDesc::default();
        let label = ElementId(2);
        let color = UiColor::hex(0xffffff);
        ui.draw_list.layers.push(DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: Vec::new(),
            texts: vec![UiTextArea {
                element: label,
                rect: UiRect::new(0.0, 0.0, 150.0, 50.0),
                color,
                outline: None,
                emissive: 1.0,
            }],
        });
        let size = (160, 100);
        for (index, content) in ["Ready", "Paused"].into_iter().enumerate() {
            let mut buffer = fonts.text_buffer(
                &TextProps {
                    font: None,
                    content: content.to_owned(),
                    size: TextSize::Token(SizeToken::Body),
                    color,
                    outline: None,
                    emissive: 1.0,
                },
                &UiViewport::default(),
            );
            buffer.shape_until_scroll(fonts.system_mut(), false);
            ui.texts.insert(label, Arc::new(buffer));
            for _ in 0..2 {
                text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, size)
                    .unwrap();
                assert_eq!(text.ready, [true]);
                text.finish_frame();
                assert_eq!(text.preparations, index + 1);
                assert_eq!(text.trims, index + 1);
            }
        }
        ui.draw_list.layers[0].texts[0].color = UiColor::hex(0x00ff00);
        text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, size)
            .unwrap();
        text.finish_frame();
        assert_eq!(text.preparations, 3);
        text.prepare(
            &device,
            &queue,
            &UiDrawSet::all(&ui),
            &mut fonts,
            (320, 200),
        )
        .unwrap();
        text.finish_frame();
        assert_eq!(text.preparations, 4);

        ui.texts.clear();
        for _ in 0..2 {
            assert!(
                matches!(text.prepare(&device,&queue,&UiDrawSet::all(&ui),&mut fonts,size), Err(UiTextError::MissingText(id)) if id == label)
            );
            text.finish_frame();
        }
        assert_eq!(text.preparations, 6);
    }

    #[test]
    fn only_a_text_with_smaller_glyph_images_has_a_picture_and_keeps_it_until_the_size_changes() {
        use phi_ui::{SizeToken, TextProps, TextSize, UiRect, UiViewport};

        let (device, queue) = device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        let label = ElementId(2);
        let color = UiColor::hex(0xffffff);
        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers.push(DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: Vec::new(),
            texts: vec![UiTextArea {
                element: label,
                rect: UiRect::new(0.0, 0.0, 150.0, 50.0),
                color,
                outline: None,
                emissive: 1.0,
            }],
        });
        let mut pictures = |text: &mut UiText, content: &str, size| {
            let mut buffer = fonts.text_buffer(
                &TextProps {
                    font: None,
                    content: content.to_owned(),
                    size: TextSize::Token(SizeToken::Body),
                    color,
                    outline: None,
                    emissive: 1.0,
                },
                &UiViewport::default(),
            );
            buffer.shape_until_scroll(fonts.system_mut(), false);
            ui.texts.insert(label, Arc::new(buffer));
            text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, size)
                .expect("text preparation");
            text.reduced[0].picture_views()
        };

        assert!(pictures(&mut text, "Ready", (160, 100)).is_empty());
        text.largest_line = 10.0;
        let first = pictures(&mut text, "Go", (160, 100));
        assert_eq!(first.len(), 1);
        assert_eq!(pictures(&mut text, "Stop", (160, 100)), first);
        assert_ne!(pictures(&mut text, "Stop", (320, 200)), first);
    }

    #[test]
    fn a_hidden_layer_does_not_prepare_the_same_visible_glyphs_again() {
        use phi_ui::{
            Element, ElementProps, LayerProps, OwnerId, SizeToken, TextProps, TextSize, UiDrawList,
            UiLayout, UiTree, UiViewport,
        };

        let (device, queue) = device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &EngineShaders::STANDARD,
        );
        let mut tree = UiTree::new();
        let mut layout = UiLayout::default();
        let mut ui = UiFrameDesc::default();
        let label = ElementId(2);
        let layer = |visible| Element {
            owner: OwnerId(1),
            parent: None,
            props: ElementProps::Layer(LayerProps {
                visible,
                ..LayerProps::default()
            }),
        };
        tree.insert(ElementId(1), layer(true)).unwrap();
        tree.insert(
            label,
            Element {
                owner: OwnerId(1),
                parent: Some(ElementId(1)),
                props: ElementProps::Text(TextProps {
                    font: None,
                    content: "Ready".to_owned(),
                    size: TextSize::Token(SizeToken::Body),
                    color: UiColor::hex(0xffffff),
                    outline: None,
                    emissive: 1.0,
                }),
            },
        )
        .unwrap();
        let viewport = UiViewport::default();
        let size = (viewport.width, viewport.height);
        for id in [None, Some(ElementId(3))] {
            if let Some(id) = id {
                tree.insert(id, layer(false)).unwrap();
            }
            assert!(layout.update(&tree, &viewport, &mut fonts));
            ui.draw_list = UiDrawList::build(&tree, &layout, None);
            assert_eq!(ui.draw_list.layers[0].texts.len(), 1);
            ui.texts
                .insert(label, Arc::clone(layout.text(label).unwrap()));
            text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, size)
                .unwrap();
            text.finish_frame();
        }
        assert_eq!(text.preparations, 1);
        assert_eq!(text.trims, 1);
    }
}
