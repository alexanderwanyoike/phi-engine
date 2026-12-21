use std::collections::HashMap;
use std::sync::Arc;

use glyphon::{
    Buffer, ContentType, CustomGlyph, CustomGlyphId, FontSystem, RasterizeCustomGlyphRequest,
    RasterizedCustomGlyph,
};
use phi_render::{GlyphOutlines, OutlineKey, OutlineMask};
use phi_ui::UiTextArea;

use crate::ui_text::glyph_color;

/// The number of custom glyph ids of glyphon.
const ID_COUNT: usize = CustomGlyphId::MAX as usize + 1;

/// All ids name a mask, so the atlas must start again before a new mask can have an id.
#[derive(Debug)]
pub(crate) struct IdsUsed;

/// The outline masks of the text areas as glyphon custom glyphs, which glyphon draws before the
/// letters of their area.
pub(crate) struct OutlineGlyphs {
    outlines: GlyphOutlines,
    /// Glyphon caches the image of a custom glyph by its id, so an id names one mask for the
    /// life of the atlas.
    ids: HashMap<OutlineKey, CustomGlyphId>,
    /// The masks used since the last trim, for the rasterize callback. Glyphon rasterizes all
    /// glyphs used since the trim of its atlas again when the atlas grows.
    frame: HashMap<CustomGlyphId, Arc<OutlineMask>>,
    limit: usize,
}

impl OutlineGlyphs {
    pub(crate) fn new() -> Self {
        Self::with_limit(ID_COUNT)
    }

    pub(crate) fn with_limit(limit: usize) -> Self {
        Self {
            outlines: GlyphOutlines::new(),
            ids: HashMap::new(),
            frame: HashMap::new(),
            limit: limit.min(ID_COUNT),
        }
    }

    /// The custom glyphs of the outline of a text area, placed in the area. The masks are at the
    /// size of the glyph images of the text, which is its size divided by the divisor.
    pub(crate) fn area(
        &mut self,
        system: &mut FontSystem,
        buffer: &Buffer,
        area: &UiTextArea,
        divisor: u32,
    ) -> Result<Vec<CustomGlyph>, IdsUsed> {
        let Some(outline) = area.outline else {
            return Ok(Vec::new());
        };
        let color = glyph_color(outline.color);
        let scale = 1.0 / divisor as f32;
        // Glyphon multiplies the place and size of a custom glyph by the scale of its area.
        let unscale = divisor as f32;
        let (left, top) = (area.rect.x * scale, area.rect.y * scale);
        let mut glyphs = Vec::new();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let physical = glyph.physical((left, (area.rect.y + run.line_y) * scale), scale);
                let key = OutlineKey::new(physical.cache_key, outline.width * scale);
                let Some(mask) = self.outlines.mask(system, key) else {
                    continue;
                };
                let id = match self.ids.get(&key) {
                    Some(&id) => id,
                    None if self.ids.len() >= self.limit => return Err(IdsUsed),
                    None => {
                        let id = self.ids.len() as CustomGlyphId;
                        self.ids.insert(key, id);
                        id
                    }
                };
                glyphs.push(CustomGlyph {
                    id,
                    left: ((physical.x + mask.left) as f32 - left) * unscale,
                    top: ((physical.y - mask.top) as f32 - top) * unscale,
                    // Glyphon asks for an image of this size and panics if the bytes do not fill it.
                    width: mask.width as f32 * unscale,
                    height: mask.height as f32 * unscale,
                    color: Some(color),
                    snap_to_physical_pixel: true,
                    metadata: 0,
                });
                self.frame.insert(id, mask);
            }
        }
        Ok(glyphs)
    }

    pub(crate) fn rasterize(
        &self,
        request: RasterizeCustomGlyphRequest,
    ) -> Option<RasterizedCustomGlyph> {
        let mask = self.frame.get(&request.id)?;
        (u32::from(request.width) == mask.width && u32::from(request.height) == mask.height).then(
            || RasterizedCustomGlyph {
                data: mask.data.clone(),
                content_type: ContentType::Mask,
            },
        )
    }

    /// Forgets all ids, for a new atlas.
    pub(crate) fn reset(&mut self) {
        self.ids.clear();
        self.frame.clear();
    }

    pub(crate) fn trim(&mut self) {
        self.frame.clear();
        self.outlines.trim();
    }
}

#[cfg(test)]
mod tests {
    use glyphon::SubpixelBin;
    use phi_ui::{
        AreaOutline, SizeToken, TextProps, TextSize, UiColor, UiFonts, UiRect, UiViewport,
    };

    use super::*;

    fn buffer(fonts: &mut UiFonts, content: &str) -> Buffer {
        let mut buffer = fonts.text_buffer(
            &TextProps {
                emissive: 1.0,
                font: None,
                content: content.to_owned(),
                size: TextSize::Token(SizeToken::Title),
                color: UiColor::hex(0xffffff),
                outline: None,
            },
            &UiViewport::default(),
        );
        buffer.shape_until_scroll(fonts.system_mut(), false);
        buffer
    }

    fn request(glyph: &CustomGlyph) -> RasterizeCustomGlyphRequest {
        RasterizeCustomGlyphRequest {
            id: glyph.id,
            width: glyph.width as u16,
            height: glyph.height as u16,
            x_bin: SubpixelBin::Zero,
            y_bin: SubpixelBin::Zero,
            scale: 1.0,
        }
    }

    #[test]
    fn a_mask_stays_ready_for_the_rasterize_callback_until_the_trim() {
        let mut fonts = UiFonts::new();
        let mut glyphs = OutlineGlyphs::new();
        let area = UiTextArea {
            emissive: 1.0,
            element: phi_ui::ElementId(1),
            rect: UiRect::new(0.0, 0.0, 200.0, 100.0),
            color: UiColor::hex(0xffffff),
            outline: Some(AreaOutline {
                width: 2.0,
                color: UiColor::hex(0xff0000),
            }),
        };
        let first = buffer(&mut fonts, "H");
        let second = buffer(&mut fonts, "O");

        let h = glyphs
            .area(fonts.system_mut(), &first, &area, 1)
            .expect("an id for H");
        glyphs
            .area(fonts.system_mut(), &second, &area, 1)
            .expect("an id for O");
        assert!(
            glyphs.rasterize(request(&h[0])).is_some(),
            "the H of the first prepare since the trim has its mask"
        );
        glyphs.trim();
        assert!(glyphs.rasterize(request(&h[0])).is_none());
    }
}
