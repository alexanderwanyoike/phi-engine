//! The glyph atlas of interface text with the device limits of WebGL2.

use std::sync::Arc;

use glyphon::{Cache, SwashCache};
use phi_render::UiFrameDesc;
use phi_ui::{DrawLayer, ElementId, UiColor, UiFonts, UiTextArea};

use crate::ui_draw_set::UiDrawSet;
use crate::ui_text::UiText;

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

const EXO_PATH: &str = "fonts/Exo2-Regular.ttf";
const EXO_2: &[u8] = include_bytes!("../../phi_ui/tests/fonts/Exo2-Variable.ttf");
const SIZE_4K: (u32, u32) = (3840, 2160);
/// WebGL2 can have no 4K texture, so the test draws the 4K window into a picture of half
/// the size. The text keeps the glyph images of 4K.
const PICTURE: (u32, u32) = (SIZE_4K.0 / 2, SIZE_4K.1 / 2);

/// One text of a layer to draw: its content, its font and its letter height in UI units.
struct LayerText {
    content: &'static str,
    font: Option<&'static str>,
    height: f32,
}

/// A layer with the boxes of its glyphs that are not spaces, in physical pixels.
struct DrawnLayer {
    glyphs: Vec<phi_ui::UiRect>,
}

/// The texts in a 4K window with text scale 2, one layer for each text, drawn on a device
/// with the limits of WebGL2. Gives the layers, the RGBA pixels and the text error.
fn draw_with_webgl2_limits(
    texts: &[LayerText],
    viewport: phi_ui::UiViewport,
) -> (
    Vec<DrawnLayer>,
    Vec<u8>,
    Result<(), crate::ui_text_error::UiTextError>,
) {
    use phi_ui::{FontPath, TextProps, TextSize, UiRect};

    let (device, queue) = webgl2_device();
    let mut fonts = UiFonts::with_fonts([(EXO_PATH, EXO_2)]).expect("Exo 2 loads");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut text = UiText::new(&device, &queue, &Cache::new(&device), format);
    let color = UiColor::hex(0xffffff);
    let mut ui = UiFrameDesc::default();
    let mut drawn = Vec::new();
    for (index, layer_text) in texts.iter().enumerate() {
        let mut buffer = fonts.text_buffer(
            &TextProps {
                font: layer_text.font.map(FontPath::new),
                content: layer_text.content.to_owned(),
                size: TextSize::Height(layer_text.height),
                color,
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
                    .filter(|glyph| !layer_text.content[glyph.start..glyph.end].trim().is_empty())
                    .map(move |glyph| UiRect::new(glyph.x, run.line_top, glyph.w, run.line_height))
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
                rect: UiRect::new(0.0, 0.0, SIZE_4K.0 as f32, SIZE_4K.1 as f32),
                color,
            }],
        });
    }
    let prepared = text.prepare(&device, &queue, &UiDrawSet::all(&ui), &mut fonts, SIZE_4K);

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: PICTURE.0,
            height: PICTURE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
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
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        for layer in 0..texts.len() {
            text.render(layer, &mut rpass).expect("the text draws");
        }
    }
    let readback = crate::readback::Readback::copy_texels(&device, &mut encoder, &texture);
    queue.submit([encoder.finish()]);
    let (sender, receiver) = std::sync::mpsc::channel();
    readback.read_raw(move |bytes| sender.send(bytes).expect("the test waits"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the copy ends");
    let pixels = receiver.recv().expect("the copy ends").expect("the pixels");
    (drawn, pixels, prepared)
}

/// The glyph boxes of a layer that have no pixel brighter than half white in them.
fn glyphs_without_ink(layer: &DrawnLayer, pixels: &[u8]) -> usize {
    let half = |value: f32, limit: u32| ((value / 2.0).max(0.0) as u32).min(limit);
    layer
        .glyphs
        .iter()
        .filter(|glyph| {
            let x_range = half(glyph.x, PICTURE.0)..half(glyph.x + glyph.width, PICTURE.0);
            let y_range = half(glyph.y, PICTURE.1)..half(glyph.y + glyph.height, PICTURE.1);
            !y_range.into_iter().any(|y| {
                x_range
                    .clone()
                    .any(|x| pixels[((y * PICTURE.0 + x) * 4) as usize] > 128)
            })
        })
        .count()
}

fn viewport_4k_text_scale_2() -> phi_ui::UiViewport {
    phi_ui::UiViewport {
        text_scale: 2.0,
        ..phi_ui::UiViewport::new(SIZE_4K.0, SIZE_4K.1, 1.0)
    }
}

#[test]
fn a_title_at_the_largest_size_at_4k_and_text_scale_2_draws_each_glyph_with_the_limits_of_webgl2() {
    // Exo 2 has wide capitals, and these two titles fill the atlas of WebGL2 at this size.
    for content in ["WORLD MAP", "@WMQ"] {
        let title = LayerText {
            content,
            font: Some(EXO_PATH),
            height: 160.0,
        };
        let (layers, pixels, prepared) =
            draw_with_webgl2_limits(&[title], viewport_4k_text_scale_2());
        let missing = glyphs_without_ink(&layers[0], &pixels);
        assert_eq!(
            missing,
            0,
            "{content}: {missing} of {} glyphs have no ink ({prepared:?})",
            layers[0].glyphs.len()
        );
        prepared.expect("the title prepares");
    }
}
