use std::sync::Arc;

use cosmic_text::{CacheKey, SwashCache};
use phi_render::{GlyphOutlines, OutlineMask};
use phi_ui::{FontPath, TextProps, TextSize, UiColor, UiFonts, UiViewport};

const COLOR_FONT: &str = "fonts/ColorGlyph-Regular.ttf";

/// The cache key of the first glyph of `text` in `font`, at a scale of 2.
fn first_glyph(fonts: &mut UiFonts, font: Option<&str>, text: &str) -> CacheKey {
    let mut buffer = fonts.text_buffer(
        &TextProps {
            content: text.to_owned(),
            font: font.map(FontPath::new),
            size: TextSize::Title,
            color: UiColor::hex(0xff_ffff),
            outline: None,
        },
        &UiViewport::new(3840, 2160, 1.0),
    );
    buffer.shape_until_scroll(fonts.system_mut(), false);
    let run = buffer.layout_runs().next().expect("one line");
    run.glyphs[0].physical((0.0, 0.0), 1.0).cache_key
}

/// Alpha pixels with the place of their top left corner, in pixels right of and above the
/// glyph origin, as swash gives them.
struct Coverage {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl Coverage {
    fn of_mask(mask: &OutlineMask) -> Self {
        Self {
            left: mask.left,
            top: mask.top,
            width: mask.width,
            height: mask.height,
            data: mask.data.clone(),
        }
    }

    /// Covered means at least half of the pixel, at `x` right of the origin and `y` below it.
    fn covers(&self, x: i32, y: i32) -> bool {
        let (column, row) = (x - self.left, y + self.top);
        if column < 0 || row < 0 || column >= self.width as i32 || row >= self.height as i32 {
            return false;
        }
        self.data[row as usize * self.width as usize + column as usize] >= 128
    }

    fn rows(&self) -> std::ops::Range<i32> {
        -self.top..self.height as i32 - self.top
    }

    fn columns(&self) -> std::ops::Range<i32> {
        self.left..self.left + self.width as i32
    }
}

/// The pixels that `outline` covers from the first covered pixel of `fill` outwards, and from
/// the first pixel of the counter inwards, along one line through the middle of an `O`.
fn ring_widths(fill: &Coverage, outline: &Coverage, line: Vec<(i32, i32)>) -> [usize; 4] {
    let filled: Vec<bool> = line.iter().map(|&(x, y)| fill.covers(x, y)).collect();
    let outlined: Vec<bool> = line.iter().map(|&(x, y)| outline.covers(x, y)).collect();
    let first = filled
        .iter()
        .position(|&f| f)
        .expect("the line crosses the O");
    let last = filled.iter().rposition(|&f| f).unwrap();
    let counter_start = first + filled[first..].iter().position(|&f| !f).unwrap();
    let counter_end = last - filled[..=last].iter().rev().position(|&f| !f).unwrap();
    let run = |range: Box<dyn Iterator<Item = usize>>| {
        range.take_while(|&i| outlined[i] && !filled[i]).count()
    };
    [
        run(Box::new((0..first).rev())),
        run(Box::new(last + 1..line.len())),
        run(Box::new(counter_start..=counter_end)),
        run(Box::new((counter_start..=counter_end).rev())),
    ]
}

#[test]
fn the_outline_of_an_o_is_a_ring_of_its_width_outside_the_fill() {
    let mut fonts = UiFonts::new();
    let glyph = first_glyph(&mut fonts, None, "O");
    let image = SwashCache::new()
        .get_image_uncached(fonts.system_mut(), glyph)
        .expect("the fill of O");
    let fill = Coverage {
        left: image.placement.left,
        top: image.placement.top,
        width: image.placement.width,
        height: image.placement.height,
        data: image.data,
    };
    let mut outlines = GlyphOutlines::new();
    let outline = Coverage::of_mask(
        &outlines
            .mask(fonts.system_mut(), glyph, 4.0)
            .expect("the outline of O"),
    );

    let middle_row = (fill.rows().start + fill.rows().end) / 2;
    let middle_column = (fill.columns().start + fill.columns().end) / 2;
    let across: Vec<_> = (fill.left - 12..fill.left + fill.width as i32 + 12)
        .map(|x| (x, middle_row))
        .collect();
    let down: Vec<_> = (fill.rows().start - 12..fill.rows().end + 12)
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
        outlines.mask(fonts.system_mut(), dot, 4.0).is_none(),
        "the colour glyph got an outline"
    );
    // The H of the same font has curves and no colour layers.
    let letter = first_glyph(&mut fonts, Some(COLOR_FONT), "H");
    assert!(outlines.mask(fonts.system_mut(), letter, 4.0).is_some());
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
            .mask(fonts.system_mut(), glyph, 4.0)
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
