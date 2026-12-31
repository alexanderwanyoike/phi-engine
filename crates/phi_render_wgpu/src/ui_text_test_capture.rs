//! Pictures of interface text for the tests, on devices with a chosen texture limit.

use std::sync::Arc;

use glyphon::Cache;
use phi_render::UiFrameDesc;
use phi_ui::{DrawLayer, ElementId, UiColor, UiFonts, UiTextArea};

use crate::ui_draw_set::UiDrawSet;
use crate::ui_text::UiText;

/// A device with the limits of WebGL2 in wgpu, with textures of at most 2048 pixels.
pub(crate) fn webgl2_device() -> (wgpu::Device, wgpu::Queue) {
    let limits = wgpu::Limits::downlevel_webgl2_defaults();
    assert_eq!(limits.max_texture_dimension_2d, 2048);
    device_with(limits)
}

fn device_with(limits: wgpu::Limits) -> (wgpu::Device, wgpu::Queue) {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("text_atlas_limits_test"),
        required_limits: limits,
        ..wgpu::DeviceDescriptor::default()
    }))
    .expect("a device with the limits")
}

/// A device with the texture limit of the GPU, at least 8192 pixels.
pub(crate) fn large_texture_device() -> (wgpu::Device, wgpu::Queue) {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    let largest = adapter.limits().max_texture_dimension_2d;
    assert!(largest >= 8192, "the GPU has textures of {largest} pixels");
    device_with(wgpu::Limits {
        max_texture_dimension_2d: largest,
        ..wgpu::Limits::downlevel_webgl2_defaults()
    })
}

pub(crate) const EXO_PATH: &str = "fonts/Exo2-Regular.ttf";
pub(crate) const EXO_2: &[u8] = include_bytes!("../../phi_ui/tests/fonts/Exo2-Variable.ttf");
pub(crate) const SIZE_4K: (u32, u32) = (3840, 2160);
/// WebGL2 can have no 4K texture, so the test draws the 4K window into a picture of half
/// the size. The text keeps the glyph images of 4K.
pub(crate) const PICTURE: (u32, u32) = (SIZE_4K.0 / 2, SIZE_4K.1 / 2);

/// One text of a layer to draw: its content, its font, its letter height in UI units and the
/// top left corner of its box in pixels.
pub(crate) struct LayerText {
    pub(crate) content: String,
    pub(crate) font: Option<&'static str>,
    pub(crate) height: f32,
    pub(crate) corner: (f32, f32),
    pub(crate) outline: Option<phi_ui::AreaOutline>,
}

/// A layer with the boxes of its glyphs that are not spaces, in physical pixels.
pub(crate) struct DrawnLayer {
    pub(crate) glyphs: Vec<phi_ui::UiRect>,
}

/// The window that the texts are for, and the picture that the test draws it into.
pub(crate) struct TextTarget {
    pub(crate) window: (u32, u32),
    pub(crate) picture: (u32, u32),
    pub(crate) format: wgpu::TextureFormat,
    /// Whether all texts are in one layer, in place of one layer for each text.
    pub(crate) one_layer: bool,
}

/// The texts in a 4K window with text scale 2, one layer for each text, drawn on the device.
/// Gives the layers, the RGBA pixels and the text error.
pub(crate) fn draw_texts(
    device: (wgpu::Device, wgpu::Queue),
    texts: &[LayerText],
    viewport: phi_ui::UiViewport,
) -> (
    Vec<DrawnLayer>,
    Vec<u8>,
    Result<(), crate::ui_text_error::UiTextError>,
) {
    let target = TextTarget {
        window: SIZE_4K,
        picture: PICTURE,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        one_layer: false,
    };
    draw_texts_into(device, texts, viewport, &target)
}

/// The texts drawn into a transparent picture. Gives the box of the glyphs of each text, the
/// pixels in the format of the target and the text error.
pub(crate) fn draw_texts_into(
    device: (wgpu::Device, wgpu::Queue),
    texts: &[LayerText],
    viewport: phi_ui::UiViewport,
    target: &TextTarget,
) -> (
    Vec<DrawnLayer>,
    Vec<u8>,
    Result<(), crate::ui_text_error::UiTextError>,
) {
    TextFrames::new(device, target.format).draw(texts, viewport, target)
}

/// One text pass that draws one frame after the other.
pub(crate) struct TextFrames {
    device: wgpu::Device,
    queue: wgpu::Queue,
    fonts: UiFonts,
    text: UiText,
}

impl TextFrames {
    pub(crate) fn new(
        (device, queue): (wgpu::Device, wgpu::Queue),
        format: wgpu::TextureFormat,
    ) -> Self {
        let fonts = UiFonts::with_fonts([(EXO_PATH, EXO_2)]).expect("Exo 2 loads");
        let text = UiText::new(
            &device,
            &queue,
            &Cache::new(&device),
            format,
            &crate::engine_shaders::EngineShaders::STANDARD,
        );
        Self {
            device,
            queue,
            fonts,
            text,
        }
    }

    /// Draws the texts as `draw_texts_into` does, as the next frame of this text pass.
    pub(crate) fn draw(
        &mut self,
        texts: &[LayerText],
        viewport: phi_ui::UiViewport,
        target: &TextTarget,
    ) -> (
        Vec<DrawnLayer>,
        Vec<u8>,
        Result<(), crate::ui_text_error::UiTextError>,
    ) {
        use phi_ui::{FontPath, TextProps, TextSize, UiRect};

        let Self {
            device,
            queue,
            fonts,
            text,
        } = self;
        let color = UiColor::hex(0xffffff);
        let mut ui = UiFrameDesc::default();
        let mut drawn = Vec::new();
        for (index, layer_text) in texts.iter().enumerate() {
            let mut buffer = fonts.text_buffer(
                &TextProps {
                    font: layer_text.font.map(FontPath::new),
                    content: layer_text.content.clone(),
                    size: TextSize::Height(layer_text.height),
                    color,
                    outline: None,
                    emissive: 1.0,
                },
                &viewport,
            );
            buffer.set_size(Some(SIZE_4K.0 as f32), None);
            buffer.shape_until_scroll(fonts.system_mut(), false);
            let glyphs = buffer
                .layout_runs()
                .flat_map(|run| {
                    run.glyphs
                        .iter()
                        .filter(|glyph| {
                            !layer_text.content[glyph.start..glyph.end].trim().is_empty()
                        })
                        .map(move |glyph| {
                            UiRect::new(
                                layer_text.corner.0 + glyph.x,
                                layer_text.corner.1 + run.line_top,
                                glyph.w,
                                run.line_height,
                            )
                        })
                })
                .collect();
            drawn.push(DrawnLayer { glyphs });
            let label = ElementId(100 + index as u32);
            ui.texts.insert(label, Arc::new(buffer));
            ui.draw_list.layers.push(DrawLayer {
                layer: ElementId(index as u32),
                order: index as i32,
                bloom: false,
                graphics: Vec::new(),
                texts: vec![UiTextArea {
                    element: label,
                    rect: UiRect::new(
                        layer_text.corner.0,
                        layer_text.corner.1,
                        SIZE_4K.0 as f32,
                        SIZE_4K.1 as f32,
                    ),
                    color,
                    outline: layer_text.outline,
                    emissive: 1.0,
                }],
            });
        }
        if target.one_layer {
            let texts = ui.draw_list.layers.drain(1..).flat_map(|layer| layer.texts);
            let texts: Vec<_> = texts.collect();
            ui.draw_list.layers[0].texts.extend(texts);
        }
        let set = UiDrawSet::all(&ui);
        let prepared = text.prepare(device, queue, &set, fonts, target.window);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: target.picture.0,
                height: target.picture.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: target.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            for layer in 0..set.layers.len() {
                text.render(layer, &mut rpass).expect("the text draws");
            }
        }
        let readback = crate::readback::Readback::copy_texels(device, &mut encoder, &texture);
        queue.submit([encoder.finish()]);
        text.finish_frame();
        let (sender, receiver) = std::sync::mpsc::channel();
        readback.read_raw(move |bytes| sender.send(bytes).expect("the test waits"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the copy ends");
        let pixels = receiver.recv().expect("the copy ends").expect("the pixels");
        (drawn, pixels, prepared)
    }
}

pub(crate) fn viewport_4k_text_scale_2() -> phi_ui::UiViewport {
    phi_ui::UiViewport {
        text_scale: 2.0,
        ..phi_ui::UiViewport::new(SIZE_4K.0, SIZE_4K.1, 1.0)
    }
}
