use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use cosmic_text::{CacheKey, CacheKeyFlags, FontSystem};
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Angle, Cap, Format, Join, Stroke, Transform, Vector};
use swash::Tag;

/// The alpha pixels of the outline of one glyph. `left` and `top` place the top left corner
/// right of and above the glyph origin, as swash places the glyph image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineMask {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// A glyph and an outline width in steps of 1/4 pixel. Each key has one outline mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutlineKey {
    glyph: CacheKey,
    quarter_pixels: u32,
}

impl OutlineKey {
    pub fn new(glyph: CacheKey, width: f32) -> Self {
        Self {
            glyph,
            quarter_pixels: (width * 4.0).round() as u32,
        }
    }
}

/// The outline masks of glyphs, by glyph key and outline width.
pub struct GlyphOutlines {
    context: ScaleContext,
    masks: HashMap<OutlineKey, Option<Arc<OutlineMask>>>,
    used: HashSet<OutlineKey>,
}

impl GlyphOutlines {
    pub fn new() -> Self {
        Self {
            context: ScaleContext::new(),
            masks: HashMap::new(),
            used: HashSet::new(),
        }
    }

    /// The outline of `glyph` that shows `width` pixels outside the letter. The width snaps to
    /// steps of 1/4 pixel. A glyph with no curves, such as a space or a bitmap glyph, has no
    /// outline. A colour glyph has none either, also when it has curves under its colours.
    pub fn mask(
        &mut self,
        system: &mut FontSystem,
        glyph: CacheKey,
        width: f32,
    ) -> Option<Arc<OutlineMask>> {
        let key = OutlineKey::new(glyph, width);
        if key.quarter_pixels == 0 {
            return None;
        }
        self.used.insert(key);
        let context = &mut self.context;
        self.masks
            .entry(key)
            .or_insert_with(|| stroke(context, system, key).map(Arc::new))
            .clone()
    }

    /// Forgets the masks that were not used since the last trim. The renderers trim once a
    /// frame, so the cache holds only the glyphs on the screen.
    pub fn trim(&mut self) {
        let used = std::mem::take(&mut self.used);
        self.masks.retain(|key, _| used.contains(key));
    }
}

impl Default for GlyphOutlines {
    fn default() -> Self {
        Self::new()
    }
}

/// Strokes the curves of the glyph with the scaler settings of cosmic-text 0.19 `swash_image`
/// (MIT or Apache 2.0, see THIRD_PARTY.md), so
/// the stroke follows the fill pixel for pixel. The stroke is centred on the curves, so it is
/// two times the width and the fill covers the inner half.
fn stroke(
    context: &mut ScaleContext,
    system: &mut FontSystem,
    key: OutlineKey,
) -> Option<OutlineMask> {
    let glyph = key.glyph;
    let font = system.get_font(glyph.font_id, glyph.font_weight)?;
    let face = font.as_swash();
    let weight_tag = Tag::from_be_bytes(*b"wght");
    let mut builder = context
        .builder(face)
        .size(f32::from_bits(glyph.font_size_bits))
        .hint(!glyph.flags.contains(CacheKeyFlags::DISABLE_HINTING));
    if let Some(weight) = face.variations().find_by_tag(weight_tag) {
        builder = builder.normalized_coords(face.variations().normalized_coords([(
            weight_tag,
            f32::from(glyph.font_weight.0).clamp(weight.min_value(), weight.max_value()),
        )]));
    }
    let mut scaler = builder.build();
    if scaler.scale_color_outline(glyph.glyph_id).is_some()
        || scaler
            .scale_color_bitmap(glyph.glyph_id, StrikeWith::BestFit)
            .is_some()
    {
        return None;
    }
    let offset = if glyph.flags.contains(CacheKeyFlags::PIXEL_FONT) {
        Vector::new(
            glyph.x_bin.as_float().round(),
            glyph.y_bin.as_float().round(),
        )
    } else {
        Vector::new(glyph.x_bin.as_float(), glyph.y_bin.as_float())
    };
    let mut style = Stroke::new(2.0 * key.quarter_pixels as f32 / 4.0);
    style.join(Join::Round).cap(Cap::Round);
    let image = Render::new(&[Source::Outline])
        .format(Format::Alpha)
        .offset(offset)
        .transform(
            glyph
                .flags
                .contains(CacheKeyFlags::FAKE_ITALIC)
                .then(|| Transform::skew(Angle::from_degrees(14.0), Angle::from_degrees(0.0))),
        )
        .style(style)
        .render(&mut scaler, glyph.glyph_id)?;
    let placement = image.placement;
    (placement.width > 0 && placement.height > 0).then_some(OutlineMask {
        left: placement.left,
        top: placement.top,
        width: placement.width,
        height: placement.height,
        data: image.data,
    })
}
