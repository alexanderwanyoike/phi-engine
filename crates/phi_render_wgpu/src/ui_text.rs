use std::sync::Arc;

use glyphon::{
    Cache, Color, CustomGlyph, Resolution, SwashCache, TextArea, TextAtlas, TextBounds,
    TextRenderer, Viewport,
};
use phi_ui::{UiColor, UiFonts, UiTextArea};

use crate::ui_draw_set::UiDrawSet;
use crate::ui_outline_glyphs::{IdsUsed, OutlineGlyphs};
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
        self.outlines.reset();
        #[cfg(test)]
        {
            self.atlas_starts += 1;
        }
    }

    /// The outline glyphs of each text area of each layer of the set, in draw order. A layer
    /// whose glyphs need more ids than are free gives `IdsUsed`.
    fn outline_glyphs(
        &mut self,
        set: &UiDrawSet<'_>,
        fonts: &mut UiFonts,
    ) -> Vec<Result<Vec<Vec<CustomGlyph>>, IdsUsed>> {
        set.layers
            .iter()
            .map(|layer| {
                layer
                    .texts
                    .iter()
                    .map(|area| match layer.buffers.get(&area.element) {
                        Some(buffer) => self.outlines.area(fonts.system_mut(), buffer, area),
                        None => Ok(Vec::new()),
                    })
                    .collect()
            })
            .collect()
    }

    /// Shapes and uploads the glyphs of each layer of the set. A layer whose glyphs do not fit in
    /// the atlas, or whose outline glyphs need more ids than a new atlas has, draws no text, and
    /// the other layers still draw. A text area that has no shaped
    /// text in the frame does not draw, and the other text areas still draw.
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
        let mut outline_glyphs = self.outline_glyphs(set, fonts);
        if outline_glyphs.iter().any(Result::is_err) {
            self.start_atlas(device, queue);
            outline_glyphs = self.outline_glyphs(set, fonts);
        }
        let mut layers = Vec::with_capacity(set.layers.len());
        self.viewport.update(queue, Resolution { width, height });
        while self.renderers.len() < set.layers.len() {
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
        let outlines = &self.outlines;
        for ((layer, renderer), layer_outlines) in set
            .layers
            .iter()
            .zip(&mut self.renderers)
            .zip(&outline_glyphs)
        {
            let Ok(layer_outlines) = layer_outlines else {
                self.ready.push(false);
                result = result.and(Err(UiTextError::OutlineIds));
                continue;
            };
            let mut areas = Vec::with_capacity(layer.texts.len());
            let mut inputs = Vec::with_capacity(layer.texts.len());
            for (text, custom_glyphs) in layer.texts.iter().zip(layer_outlines) {
                match layer.buffers.get(&text.element) {
                    Some(buffer) => {
                        inputs.push((*text, Arc::clone(buffer)));
                        areas.push(TextArea {
                            buffer,
                            left: text.rect.x,
                            top: text.rect.y,
                            scale: 1.0,
                            bounds,
                            default_color: glyph_color(text.color),
                            custom_glyphs,
                        });
                    }
                    None => result = result.and(Err(UiTextError::MissingText(text.element))),
                }
            }
            #[cfg(test)]
            {
                self.preparations += 1;
            }
            layers.push(inputs);
            let prepared = renderer
                .prepare_with_custom(
                    device,
                    queue,
                    fonts.system_mut(),
                    &mut self.atlas,
                    &self.viewport,
                    areas,
                    &mut self.swash,
                    |request| outlines.rasterize(request),
                )
                .map_err(UiTextError::from);
            self.ready.push(prepared.is_ok());
            result = result.and(prepared);
        }
        if result.is_ok() {
            self.previous = Some(PreparedText { size, layers });
        }
        result
    }

    pub(crate) fn invalidate(&mut self) {
        self.previous = None;
        self.ready.clear();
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

// Glyphon 0.12 reuses this pipeline for the atlas format, multisampling and depth state.
// Every layer uses the same warmed variant.
fn new_text_renderer(atlas: &mut TextAtlas, device: &wgpu::Device) -> TextRenderer {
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
    fn warming_text_creates_one_pipeline_and_new_layers_reuse_it() {
        let (device, queue) = device();
        let live_pipelines = || device.get_internal_counters().hal.render_pipelines.read();
        assert_eq!(live_pipelines(), 0, "the new device has no render pipeline");

        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
        );
        assert_eq!(live_pipelines(), 1, "warm-up creates the text pipeline");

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
        assert_eq!(live_pipelines(), 1, "all layers use the warmed pipeline");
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

    /// A device with the limits of WebGL2 in wgpu, with textures of at most 2048 pixels.
    fn webgl2_device() -> (wgpu::Device, wgpu::Queue) {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let limits = wgpu::Limits::downlevel_webgl2_defaults();
        assert_eq!(limits.max_texture_dimension_2d, 2048);
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("text_webgl2_limits_test"),
            required_limits: limits,
            ..wgpu::DeviceDescriptor::default()
        }))
        .expect("a device with the WebGL2 limits")
    }

    #[test]
    fn the_largest_text_size_at_4k_and_text_scale_2_fits_the_atlas_of_webgl2() {
        use phi_ui::{TextProps, TextSize, UiRect, UiViewport};

        let (device, queue) = webgl2_device();
        let mut fonts = UiFonts::new();
        let mut text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            wgpu::TextureFormat::Rgba8UnormSrgb,
        );
        let size = (3840, 2160);
        let viewport = UiViewport {
            text_scale: 2.0,
            ..UiViewport::new(size.0, size.1, 1.0)
        };
        let color = UiColor::hex(0xffffff);
        // Two title lines with 16 glyphs. Wide symbols such as W, M, Q and @ together fill the
        // atlas at this size, which gives the text error of the renderer.
        let mut buffer = fonts.text_buffer(
            &TextProps {
                font: None,
                content: "GAME OVER\nLampwarden".to_owned(),
                size: TextSize::Height(160.0),
                color,
                outline: None,
                emissive: 1.0,
            },
            &viewport,
        );
        buffer.set_size(Some(size.0 as f32), None);
        buffer.shape_until_scroll(fonts.system_mut(), false);
        let capitals = 160.0 * viewport.scale() * viewport.text_scale;
        assert_eq!(capitals, 640.0, "the capitals are 640 pixels high");
        let label = ElementId(2);
        let mut ui = UiFrameDesc::default();
        ui.texts.insert(label, Arc::new(buffer));
        ui.draw_list.layers.push(DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: Vec::new(),
            texts: vec![UiTextArea {
                element: label,
                rect: UiRect::new(0.0, 0.0, size.0 as f32, size.1 as f32),
                color,
                outline: None,
                emissive: 1.0,
            }],
        });

        text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, size)
            .expect("the glyphs fit the atlas");
    }

    #[test]
    fn each_widest_glyph_at_the_largest_text_size_is_an_image_below_1000_pixels() {
        use phi_ui::{TextProps, TextSize, UiViewport};

        // Hanken Grotesk SemiBold, which text of this size uses, has the widest W and @ of the
        // committed faces.
        let mut fonts = UiFonts::new();
        let viewport = UiViewport {
            text_scale: 2.0,
            ..UiViewport::new(3840, 2160, 1.0)
        };
        let mut buffer = fonts.text_buffer(
            &TextProps {
                font: None,
                content: "W@".to_owned(),
                size: TextSize::Height(160.0),
                color: UiColor::hex(0xffffff),
                outline: None,
                emissive: 1.0,
            },
            &viewport,
        );
        buffer.set_size(Some(3840.0), None);
        buffer.shape_until_scroll(fonts.system_mut(), false);
        let keys: Vec<_> = buffer
            .layout_runs()
            .flat_map(|run| {
                run.glyphs
                    .iter()
                    .map(|glyph| glyph.physical((0.0, 0.0), 1.0).cache_key)
            })
            .collect();
        assert_eq!(keys.len(), 2);
        let limit = wgpu::Limits::downlevel_webgl2_defaults().max_texture_dimension_2d;
        let mut swash = SwashCache::new();
        for key in keys {
            let image = swash
                .get_image_uncached(fonts.system_mut(), key)
                .expect("the glyph has an image");
            let (width, height) = (image.placement.width, image.placement.height);
            assert!(
                width < 1000 && height < 1000,
                "a glyph image of {width} by {height} pixels"
            );
            assert!(width < limit && height < limit);
        }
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
