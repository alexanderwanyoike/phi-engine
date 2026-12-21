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
