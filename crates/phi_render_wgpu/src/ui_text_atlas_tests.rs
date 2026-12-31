//! The glyph atlas of interface text with the device limits of WebGL2.

use std::sync::Arc;

use glyphon::{Cache, SwashCache};
use phi_render::UiFrameDesc;
use phi_ui::{DrawLayer, ElementId, UiColor, UiFonts, UiTextArea};

use crate::ui_draw_set::UiDrawSet;
use crate::ui_text::UiText;
use crate::ui_text_test_capture::{
    draw_texts, large_texture_device, viewport_4k_text_scale_2, webgl2_device, DrawnLayer,
    LayerText, EXO_2, EXO_PATH, PICTURE,
};

const BANGERS_PATH: &str = "fonts/Bangers-Regular.ttf";
/// Bangers (SIL OFL 1.1), a display face with wide glyphs, which project titles use.
const BANGERS: &[u8] = include_bytes!("../../phi_ui/tests/fonts/Bangers-Regular.ttf");

#[test]
fn the_largest_text_size_at_4k_and_text_scale_2_fits_the_atlas_of_webgl2() {
    for font in [None, Some(BANGERS_PATH)] {
        largest_title_fits_the_atlas_of_webgl2(font);
    }
}

fn largest_title_fits_the_atlas_of_webgl2(font: Option<&str>) {
    use phi_ui::{FontPath, TextProps, TextSize, UiRect, UiViewport};

    let (device, queue) = webgl2_device();
    let mut fonts = UiFonts::with_fonts([(BANGERS_PATH, BANGERS)]).expect("Bangers loads");
    let mut text = UiText::new(
        &device,
        &queue,
        &Cache::new(&device),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        &crate::engine_shaders::EngineShaders::STANDARD,
    );
    let size = (3840, 2160);
    let viewport = UiViewport {
        text_scale: 2.0,
        ..UiViewport::new(size.0, size.1, 1.0)
    };
    let color = UiColor::hex(0xffffff);
    // Two title lines with 16 glyphs, which fit the atlas at this size.
    let mut buffer = fonts.text_buffer(
        &TextProps {
            font: font.map(FontPath::new),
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
        .unwrap_or_else(|error| panic!("the glyphs of {font:?} do not fit the atlas: {error}"));
}

#[test]
fn each_widest_glyph_at_the_largest_text_size_is_an_image_below_1000_pixels() {
    // Hanken Grotesk SemiBold, which engine text of this size uses, and Bangers have the widest
    // W and @ of the committed faces.
    for font in [None, Some(BANGERS_PATH)] {
        widest_glyphs_are_images_below_1000_pixels(font);
    }
}

fn widest_glyphs_are_images_below_1000_pixels(font: Option<&str>) {
    use phi_ui::{FontPath, TextProps, TextSize, UiViewport};

    let mut fonts = UiFonts::with_fonts([(BANGERS_PATH, BANGERS)]).expect("Bangers loads");
    let viewport = UiViewport {
        text_scale: 2.0,
        ..UiViewport::new(3840, 2160, 1.0)
    };
    let mut buffer = fonts.text_buffer(
        &TextProps {
            font: font.map(FontPath::new),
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
            "a glyph image of {width} by {height} pixels in {font:?}"
        );
        assert!(width < limit && height < limit);
    }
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

#[test]
fn a_title_at_the_largest_size_at_4k_and_text_scale_2_draws_each_glyph_with_the_limits_of_webgl2() {
    // Exo 2 has wide capitals, and these two titles fill the atlas of WebGL2 at this size.
    for content in ["WORLD MAP", "@WMQ"] {
        let title = LayerText {
            content: content.to_owned(),
            font: Some(EXO_PATH),
            height: 160.0,
            corner: (0.0, 0.0),
            outline: None,
        };
        let (layers, pixels, prepared) =
            draw_texts(webgl2_device(), &[title], viewport_4k_text_scale_2());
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

/// The left, top, right and bottom pixel with ink in the picture, and the count of pixels with
/// ink.
fn ink_box(pixels: &[u8]) -> ([u32; 4], usize) {
    let mut found = [u32::MAX, u32::MAX, 0, 0];
    let mut count = 0;
    for (index, pixel) in pixels.chunks_exact(4).enumerate() {
        if pixel[0] > 128 {
            let (x, y) = (index as u32 % PICTURE.0, index as u32 / PICTURE.0);
            found = [
                found[0].min(x),
                found[1].min(y),
                found[2].max(x),
                found[3].max(y),
            ];
            count += 1;
        }
    }
    (found, count)
}

#[test]
fn a_title_with_smaller_glyph_images_covers_the_same_pixels_as_with_glyph_images_at_its_size() {
    let title = || LayerText {
        content: "WORLD MAP".to_owned(),
        font: Some(EXO_PATH),
        height: 160.0,
        corner: (300.0, 200.0),
        outline: None,
    };
    let viewport = viewport_4k_text_scale_2();
    let (_, reduced, prepared) = draw_texts(webgl2_device(), &[title()], viewport);
    prepared.expect("the title prepares with the limits of WebGL2");
    let (_, full, prepared) = draw_texts(large_texture_device(), &[title()], viewport);
    prepared.expect("the title prepares with large textures");
    let ((reduced_box, reduced_ink), (full_box, full_ink)) = (ink_box(&reduced), ink_box(&full));
    for (side, (reduced_side, full_side)) in reduced_box.iter().zip(full_box).enumerate() {
        assert!(
            reduced_side.abs_diff(full_side) <= 3,
            "side {side} of the ink is at {reduced_side} with smaller glyph images and at \
             {full_side} with glyph images at the size of the text"
        );
    }
    let difference = reduced_ink.abs_diff(full_ink) as f32 / full_ink as f32;
    assert!(
        difference < 0.05,
        "{reduced_ink} pixels have ink with smaller glyph images and {full_ink} at the size"
    );
}

#[test]
fn a_layer_whose_glyphs_fill_the_atlas_does_not_stop_the_next_layer_from_drawing() {
    let full = LayerText {
        content: ('!'..='~').chain('À'..='ſ').collect(),
        font: Some(EXO_PATH),
        height: 40.0,
        corner: (0.0, 0.0),
        outline: None,
    };
    let label = LayerText {
        content: "Ready".to_owned(),
        font: None,
        height: 60.0,
        corner: (0.0, 1400.0),
        outline: None,
    };
    let (layers, pixels, prepared) =
        draw_texts(webgl2_device(), &[full, label], viewport_4k_text_scale_2());
    assert!(
        matches!(
            prepared,
            Err(crate::ui_text_error::UiTextError::Prepare(
                glyphon::PrepareError::AtlasFull
            ))
        ),
        "the first layer has more glyphs than the atlas holds: {prepared:?}"
    );

    let missing = glyphs_without_ink(&layers[1], &pixels);
    assert_eq!(
        missing,
        0,
        "{missing} of {} glyphs of the next layer have no ink",
        layers[1].glyphs.len()
    );
}

#[test]
fn a_layer_before_a_layer_that_fills_the_atlas_keeps_its_glyphs() {
    let label = || LayerText {
        content: "Ready".to_owned(),
        font: None,
        height: 60.0,
        corner: (0.0, 1400.0),
        outline: None,
    };
    let full = LayerText {
        content: ('!'..='~').chain('À'..='ſ').collect(),
        font: Some(EXO_PATH),
        height: 40.0,
        corner: (0.0, 0.0),
        outline: None,
    };
    let after = LayerText {
        content: "Paused 1234567890".to_owned(),
        font: None,
        height: 60.0,
        corner: (0.0, 1800.0),
        outline: None,
    };
    let (_, alone, _) = draw_texts(webgl2_device(), &[label()], viewport_4k_text_scale_2());
    let (layers, pixels, _) = draw_texts(
        webgl2_device(),
        &[label(), full, after],
        viewport_4k_text_scale_2(),
    );
    let rows = |picture: &[u8]| {
        let row = PICTURE.0 as usize * 4;
        picture[row * 700..row * 900].to_vec()
    };
    assert!(
        glyphs_without_ink(&layers[2], &pixels) == 0,
        "the last layer draws"
    );
    assert!(
        rows(&alone) == rows(&pixels),
        "the label has the same pixels with the full layer after it"
    );
}

#[test]
fn a_title_at_the_largest_size_divides_its_glyph_images_by_the_smallest_whole_number_that_fits() {
    use phi_ui::{FontPath, TextProps, TextSize};

    let mut fonts = UiFonts::with_fonts([(EXO_PATH, EXO_2)]).expect("Exo 2 loads");
    let buffer = fonts.text_buffer(
        &TextProps {
            font: Some(FontPath::new(EXO_PATH)),
            content: "WORLD MAP".to_owned(),
            size: TextSize::Height(160.0),
            color: UiColor::hex(0xffffff),
            outline: None,
            emissive: 1.0,
        },
        &viewport_4k_text_scale_2(),
    );
    let line = buffer.metrics().line_height;
    let largest_line = wgpu::Limits::downlevel_webgl2_defaults().max_texture_dimension_2d as f32
        / crate::ui_text::LINES_ACROSS_THE_ATLAS;
    assert!(
        line > 2.0 * largest_line && line <= 3.0 * largest_line,
        "the line is {line} pixels, and the largest line is {largest_line}"
    );
    assert_eq!(crate::ui_text::raster_divisor(line, largest_line), 3);
}

/// The count of pixels that are mostly red, so the outline and not the white letters.
fn outline_pixels(pixels: &[u8]) -> usize {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[0] > 128 && pixel[1] < 64)
        .count()
}

#[test]
fn an_outlined_title_at_the_largest_size_keeps_its_outline_with_the_limits_of_webgl2() {
    // 4 UI units at 4K and text scale 2.
    let outline = phi_ui::AreaOutline {
        width: 16.0,
        color: UiColor::hex(0xff0000),
    };
    let title = || LayerText {
        content: "WORLD MAP".to_owned(),
        font: Some(EXO_PATH),
        height: 160.0,
        corner: (120.0, 60.0),
        outline: Some(outline),
    };
    let [reduced, full] = [webgl2_device(), large_texture_device()].map(|device| {
        let (_, pixels, prepared) = draw_texts(device, &[title()], viewport_4k_text_scale_2());
        prepared.expect("the title prepares");
        outline_pixels(&pixels)
    });
    assert!(full > 1000, "{full} outline pixels with large textures");
    let difference = reduced.abs_diff(full) as f32 / full as f32;
    assert!(
        difference < 0.1,
        "{reduced} outline pixels with smaller glyph images and {full} at the size"
    );
}
