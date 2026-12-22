use std::sync::Arc;

use cosmic_text::{CacheKey, SwashCache};
use phi_render::{GlyphOutlines, OutlineKey, OutlineMask};
use phi_ui::{FontPath, SizeToken, TextProps, TextSize, UiColor, UiFonts, UiViewport};

const COLOR_FONT: &str = "fonts/ColorGlyph-Regular.ttf";

/// The cache key of the first glyph of `text` in `font`, at a scale of 2.
fn first_glyph(fonts: &mut UiFonts, font: Option<&str>, text: &str) -> CacheKey {
    let mut buffer = fonts.text_buffer(
        &TextProps {
            emissive: 1.0,
            content: text.to_owned(),
            font: font.map(FontPath::new),
            size: TextSize::Token(SizeToken::Title),
            color: UiColor::hex(0xff_ffff),
            outline: None,
        },
        &UiViewport::new(3840, 2160, 1.0),
    );
    buffer.shape_until_scroll(fonts.system_mut(), false);
    let run = buffer.layout_runs().next().expect("one line");
    run.glyphs[0].physical((0.0, 0.0), 1.0).cache_key
}

/// The fill of a glyph, as an alpha mask in the same place as its outline mask.
fn fill_of(fonts: &mut UiFonts, glyph: CacheKey) -> OutlineMask {
    let image = SwashCache::new()
        .get_image_uncached(fonts.system_mut(), glyph)
        .expect("the fill of the glyph");
    OutlineMask {
        left: image.placement.left,
        top: image.placement.top,
        width: image.placement.width,
        height: image.placement.height,
        data: image.data,
    }
}

/// Covered means at least half of the pixel, at `x` right of the glyph origin and `y` below it.
fn covers(mask: &OutlineMask, x: i32, y: i32) -> bool {
    let (column, row) = (x - mask.left, y + mask.top);
    if column < 0 || row < 0 || column >= mask.width as i32 || row >= mask.height as i32 {
        return false;
    }
    mask.data[row as usize * mask.width as usize + column as usize] >= 128
}

fn rows(mask: &OutlineMask) -> std::ops::Range<i32> {
    -mask.top..mask.height as i32 - mask.top
}

fn columns(mask: &OutlineMask) -> std::ops::Range<i32> {
    mask.left..mask.left + mask.width as i32
}

/// The pixels that `outline` covers from the first covered pixel of `fill` outwards, and from
/// the first pixel of the counter inwards, along one line through the middle of an `O`.
fn ring_widths(fill: &OutlineMask, outline: &OutlineMask, line: Vec<(i32, i32)>) -> [usize; 4] {
    let filled: Vec<bool> = line.iter().map(|&(x, y)| covers(fill, x, y)).collect();
    let outlined: Vec<bool> = line.iter().map(|&(x, y)| covers(outline, x, y)).collect();
    let first = filled
        .iter()
        .position(|&f| f)
        .expect("the line crosses the O");
    let last = filled.iter().rposition(|&f| f).unwrap();
    let counter_start = first + filled[first..].iter().position(|&f| !f).unwrap();
    let counter_end = last - filled[..=last].iter().rev().position(|&f| !f).unwrap();
    let run = |range: &mut dyn Iterator<Item = usize>| {
        range.take_while(|&i| outlined[i] && !filled[i]).count()
    };
    [
        run(&mut (0..first).rev()),
        run(&mut (last + 1..line.len())),
        run(&mut (counter_start..=counter_end)),
        run(&mut (counter_start..=counter_end).rev()),
    ]
}

#[test]
fn the_outline_of_an_o_is_a_ring_of_its_width_outside_the_fill() {
    let mut fonts = UiFonts::new();
    let glyph = first_glyph(&mut fonts, None, "O");
    let fill = fill_of(&mut fonts, glyph);
    let mut outlines = GlyphOutlines::new();
    let outline = outlines
        .mask(fonts.system_mut(), OutlineKey::new(glyph, 4.0))
        .expect("the outline of O");

    let middle_row = (rows(&fill).start + rows(&fill).end) / 2;
    let middle_column = (columns(&fill).start + columns(&fill).end) / 2;
    let across: Vec<_> = (fill.left - 12..fill.left + fill.width as i32 + 12)
        .map(|x| (x, middle_row))
        .collect();
    let down: Vec<_> = (rows(&fill).start - 12..rows(&fill).end + 12)
        .map(|y| (middle_column, y))
        .collect();
    for widths in [
        ring_widths(&fill, &outline, across),
        ring_widths(&fill, &outline, down),
    ] {
        assert!(
            widths.iter().all(|width| (3..=5).contains(width)),
            "the outline is 4 pixels wide outside the fill and inside the counter, not {widths:?}"
        );
    }
}

#[test]
fn a_colour_glyph_has_no_outline() {
    let mut fonts = UiFonts::with_fonts([(
        COLOR_FONT,
        include_bytes!("../../phi_ui/tests/fonts/ColorGlyph-Regular.ttf").as_slice(),
    )])
    .expect("the colour test font");
    let mut outlines = GlyphOutlines::new();

    let dot = first_glyph(&mut fonts, Some(COLOR_FONT), "\u{25cf}");
    assert!(
        outlines
            .mask(fonts.system_mut(), OutlineKey::new(dot, 4.0))
            .is_none(),
        "the colour glyph got an outline"
    );
    // The H of the same font has curves and no colour layers.
    let letter = first_glyph(&mut fonts, Some(COLOR_FONT), "H");
    assert!(outlines
        .mask(fonts.system_mut(), OutlineKey::new(letter, 4.0))
        .is_some());
}

#[test]
fn trim_forgets_the_masks_that_the_last_frame_did_not_use() {
    let mut fonts = UiFonts::new();
    let (o, h) = (
        first_glyph(&mut fonts, None, "O"),
        first_glyph(&mut fonts, None, "H"),
    );
    let mut outlines = GlyphOutlines::new();
    let mut mask = |outlines: &mut GlyphOutlines, glyph| {
        outlines
            .mask(fonts.system_mut(), OutlineKey::new(glyph, 4.0))
            .expect("a letter has an outline")
    };
    let first_o = mask(&mut outlines, o);
    let first_h = mask(&mut outlines, h);
    outlines.trim();

    assert!(Arc::ptr_eq(&first_o, &mask(&mut outlines, o)));
    outlines.trim();

    assert!(
        !Arc::ptr_eq(&first_h, &mask(&mut outlines, h)),
        "the H that the last frame did not use is made again"
    );
}

/// A round join keeps the width at a convex corner: along the diagonal from the outer top left
/// corner of `H`, a bevel stops near 0.71 times the width and a miter reaches 1.41 times it.
/// With width 8, they stop near 5.7 and 11.3 pixels.
#[test]
fn the_outline_is_round_at_a_convex_corner() {
    let mut fonts = UiFonts::new();
    let glyph = first_glyph(&mut fonts, None, "H");
    let fill = fill_of(&mut fonts, glyph);
    let mut outlines = GlyphOutlines::new();
    let outline = outlines
        .mask(fonts.system_mut(), OutlineKey::new(glyph, 8.0))
        .expect("the outline of H");

    let left = columns(&fill)
        .find(|&x| rows(&fill).any(|y| covers(&fill, x, y)))
        .expect("the H has ink");
    let top = rows(&fill)
        .find(|&y| covers(&fill, left, y))
        .expect("the stem has a top");
    // The pixel k steps out along the diagonal has its centre (k - 0.5) * 1.41 pixels from
    // the corner: 6.4 pixels for k = 5 and 9.2 pixels for k = 7, each more than 1 pixel from 8.
    assert!(
        covers(&outline, left - 5, top - 5),
        "the outline covers 6.4 pixels out from the corner"
    );
    assert!(
        !covers(&outline, left - 7, top - 7),
        "the outline does not cover 9.2 pixels out from the corner"
    );
}

#[test]
fn a_colour_bitmap_glyph_has_no_outline_under_its_bitmap() {
    const BITMAP_FONT: &str = "fonts/ColorBitmap-Regular.ttf";
    let mut fonts = UiFonts::with_fonts([(
        BITMAP_FONT,
        include_bytes!("../../phi_ui/tests/fonts/ColorBitmap-Regular.ttf").as_slice(),
    )])
    .expect("the colour bitmap test font");
    let mut outlines = GlyphOutlines::new();

    let dot = first_glyph(&mut fonts, Some(BITMAP_FONT), "\u{25cf}");
    assert!(
        outlines
            .mask(fonts.system_mut(), OutlineKey::new(dot, 4.0))
            .is_none(),
        "the colour bitmap glyph got an outline"
    );
    // The H of the same font has curves and no bitmap.
    let letter = first_glyph(&mut fonts, Some(BITMAP_FONT), "H");
    assert!(outlines
        .mask(fonts.system_mut(), OutlineKey::new(letter, 4.0))
        .is_some());
}
