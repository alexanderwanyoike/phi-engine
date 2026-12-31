//! The edges of interface text whose glyph images are smaller than their pixels on the screen.

use phi_ui::{AreaOutline, UiColor};

use crate::ui_text_test_capture::{
    draw_texts_into, viewport_4k_text_scale_2, webgl2_device, LayerText, TextFrames, TextTarget,
    EXO_PATH,
};

/// A part of the 4K window that WebGL2 can hold at its own size. The title has the divisor 3,
/// which divides neither side.
const WINDOW: (u32, u32) = (2000, 1100);

const FORMATS: [wgpu::TextureFormat; 3] = [
    wgpu::TextureFormat::Rgba8UnormSrgb,
    wgpu::TextureFormat::Bgra8UnormSrgb,
    wgpu::TextureFormat::Rgba16Float,
];

fn target(format: wgpu::TextureFormat, one_layer: bool) -> TextTarget {
    TextTarget {
        window: WINDOW,
        picture: WINDOW,
        format,
        one_layer,
    }
}

fn title() -> LayerText {
    LayerText {
        content: "W".to_owned(),
        font: Some(EXO_PATH),
        height: 160.0,
        corner: (0.0, 0.0),
        outline: None,
    }
}

/// The channels of each pixel as numbers from 0 to 1. The alpha of an sRGB format is linear.
fn channels(format: wgpu::TextureFormat, pixels: &[u8]) -> Vec<[f32; 4]> {
    if format == wgpu::TextureFormat::Rgba16Float {
        let halves = pixels.as_chunks::<8>().0.iter().map(|pixel| {
            std::array::from_fn(|channel| {
                half::f16::from_le_bytes([pixel[channel * 2], pixel[channel * 2 + 1]]).to_f32()
            })
        });
        return halves.collect();
    }
    let bytes = pixels.as_chunks::<4>().0.iter();
    bytes
        .map(|pixel| pixel.map(|byte| f32::from(byte) / 255.0))
        .collect()
}

fn draw(format: wgpu::TextureFormat, one_layer: bool, texts: &[LayerText]) -> Vec<[f32; 4]> {
    let (_, pixels, prepared) = draw_texts_into(
        webgl2_device(),
        texts,
        viewport_4k_text_scale_2(),
        &target(format, one_layer),
    );
    prepared.expect("the texts prepare");
    channels(format, &pixels)
}

/// The place of the left edge of the ink in each row of the middle half of the title, with
/// the part of a pixel that the ink does not cover.
fn left_edges(pixels: &[[f32; 4]]) -> Vec<f32> {
    let rows: Vec<_> = pixels.chunks_exact(WINDOW.0 as usize).collect();
    let has_ink = |row: &&[[f32; 4]]| row.iter().any(|pixel| pixel[3] > 0.5);
    let first = rows.iter().position(has_ink).expect("ink");
    let last = rows.iter().rposition(has_ink).expect("ink");
    let quarter = (last - first) / 4;
    rows[first + quarter..last - quarter]
        .iter()
        .map(|row| {
            let outside = row.iter().take_while(|pixel| pixel[3] < 0.99);
            outside.map(|pixel| 1.0 - pixel[3]).sum()
        })
        .collect()
}

#[test]
fn the_edge_of_a_title_with_smaller_glyph_images_has_no_steps() {
    for format in FORMATS {
        let edges = left_edges(&draw(format, false, &[title()]));
        let moves: Vec<f32> = edges.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let mean = (edges[edges.len() - 1] - edges[0]) / moves.len() as f32;
        assert!(mean > 0.1, "the left edge of a W leans: {mean} each row");
        let still = moves.iter().filter(|step| **step < mean * 0.1).count();
        let largest = moves.iter().copied().fold(0.0, f32::max);
        assert!(
            still == 0 && largest < mean * 2.0,
            "{format:?}: the edge stays in place in {still} of {} rows and moves by up to \
             {largest} pixels in one row, with a mean of {mean}",
            moves.len()
        );
    }
}

/// The outlined label, in red, over the thick strokes of the title or away from it.
fn label(corner: (f32, f32)) -> LayerText {
    LayerText {
        content: "HHHHHHHH".to_owned(),
        font: None,
        height: 40.0,
        corner,
        outline: Some(AreaOutline {
            width: 8.0,
            color: UiColor::hex(0xff0000),
        }),
    }
}

/// The pixels that are mostly red, and that the title alone covers fully.
fn red_pixels_on_the_title(pixels: &[[f32; 4]], title: &[[f32; 4]]) -> usize {
    let both = pixels.iter().zip(title);
    both.filter(|(pixel, title)| title[3] > 0.99 && pixel[0] > 0.9 && pixel[1] < 0.1)
        .count()
}

#[test]
fn a_title_with_smaller_glyph_images_covers_only_the_texts_before_it_and_of_its_layer() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let on_the_title = (100.0, 500.0);
    let alone = draw(format, false, &[title()]);
    let red = |one_layer, texts: &[LayerText]| {
        red_pixels_on_the_title(&draw(format, one_layer, texts), &alone)
    };
    let above = red(false, &[title(), label(on_the_title)]);
    assert!(
        above > 1000,
        "a later layer has {above} pixels on the title"
    );
    assert_eq!(red(false, &[label(on_the_title), title()]), 0);
    assert_eq!(red(true, &[title(), label(on_the_title)]), 0);
}

#[test]
fn a_text_with_glyph_images_at_its_size_has_the_same_pixels_next_to_a_title_with_smaller_ones() {
    let beside = (1100.0, 500.0);
    for format in FORMATS {
        let alone = draw(format, true, &[label(beside)]);
        let next_to_title = draw(format, true, &[label(beside), title()]);
        let right_side = |pixels: &[[f32; 4]]| -> Vec<[f32; 4]> {
            let rows = pixels.chunks_exact(WINDOW.0 as usize);
            rows.flat_map(|row| row[1080..].to_vec()).collect()
        };
        assert!(right_side(&alone).iter().any(|pixel| pixel[3] > 0.99));
        assert!(
            right_side(&alone) == right_side(&next_to_title),
            "{format:?}"
        );
    }
}

#[test]
fn a_title_with_smaller_glyph_images_puts_its_colour_times_its_coverage_in_an_empty_picture() {
    // The emissive steps of `UiScenePass` add this colour to the scene.
    let pixels = draw(wgpu::TextureFormat::Rgba16Float, false, &[title()]);
    let wrong = pixels
        .iter()
        .filter(|pixel| (pixel[0] - pixel[3]).abs() > 0.01)
        .count();
    assert_eq!(wrong, 0, "the colour of white text is its coverage");
}

#[test]
fn a_new_title_in_the_next_frame_replaces_the_picture_of_the_title_before_it() {
    let target = target(wgpu::TextureFormat::Rgba8UnormSrgb, false);
    let mut frames = TextFrames::new(webgl2_device(), target.format);
    let next = |frames: &mut TextFrames, content: &str| {
        let text = LayerText {
            content: content.to_owned(),
            ..title()
        };
        let (_, pixels, prepared) = frames.draw(&[text], viewport_4k_text_scale_2(), &target);
        prepared.expect("the title prepares");
        pixels
    };
    let mut new_frames = TextFrames::new(webgl2_device(), target.format);
    let expected = next(&mut new_frames, "O");

    assert!(next(&mut frames, "W") != expected);
    assert!(next(&mut frames, "O") == expected, "the first frame of O");
    assert!(next(&mut frames, "O") == expected, "the next frame of O");
}

#[test]
fn a_title_with_smaller_glyph_images_keeps_its_pixels_before_a_layer_that_fills_the_atlas() {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let alone = draw(format, false, &[title()]);
    let full = LayerText {
        content: ('!'..='~').chain('À'..='ſ').collect(),
        height: 40.0,
        ..title()
    };
    // These glyphs are too large for the free space of the full atlas, so they take the space of
    // glyphs that no layer uses.
    let after = LayerText {
        content: "MW@ Paused 1234567890".to_owned(),
        height: 52.0,
        corner: (0.0, 860.0),
        ..title()
    };
    let (_, pixels, prepared) = draw_texts_into(
        webgl2_device(),
        &[title(), full, after],
        viewport_4k_text_scale_2(),
        &target(format, false),
    );
    assert!(
        matches!(
            prepared,
            Err(crate::ui_text_error::UiTextError::Prepare(
                glyphon::PrepareError::AtlasFull
            ))
        ),
        "the second layer has more glyphs than the atlas holds: {prepared:?}"
    );

    let pixels = channels(format, &pixels);
    let (title_rows, rows_after) = pixels.split_at(WINDOW.0 as usize * 940);
    assert!(title_rows.iter().any(|pixel| pixel[3] > 0.99));
    assert!(
        rows_after.iter().any(|pixel| pixel[3] > 0.99),
        "the last layer draws"
    );
    assert!(
        title_rows == &alone[..title_rows.len()],
        "the title has the same pixels with the full layer after it"
    );
}
