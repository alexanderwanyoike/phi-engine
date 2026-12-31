use glyphon::{
    Cache, FontSystem, PrepareError, RenderError, Resolution, SwashCache, TextArea, TextAtlas,
    TextRenderer, Viewport,
};

use crate::ui_outline_glyphs::OutlineGlyphs;
use crate::ui_reduced_picture::{ReducedPicture, ReducedPicturePass};
use crate::ui_text::new_text_renderer;

/// The texts of one layer whose glyph images are smaller than their pixels on the screen. Each
/// divisor has its own renderer, and a picture and a viewport at the target size divided by it.
#[derive(Default)]
pub(crate) struct ReducedText {
    parts: Vec<ReducedPart>,
}

struct ReducedPart {
    divisor: u32,
    viewport: Viewport,
    renderer: TextRenderer,
    picture: ReducedPicture,
    /// Whether the last prepare of the layer gave texts with this divisor.
    ready: bool,
}

/// The tools of the atlas that each prepare uses.
pub(crate) struct GlyphTools<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) queue: &'a wgpu::Queue,
    pub(crate) cache: &'a Cache,
    pub(crate) atlas: &'a mut TextAtlas,
    pub(crate) fonts: &'a mut FontSystem,
    pub(crate) swash: &'a mut SwashCache,
    pub(crate) outlines: &'a OutlineGlyphs,
    pub(crate) pictures: &'a ReducedPicturePass,
}

impl ReducedText {
    /// Prepares the texts of each divisor. A divisor that has no texts in this frame does not
    /// draw.
    pub(crate) fn prepare(
        &mut self,
        tools: &mut GlyphTools<'_>,
        texts: Vec<(u32, Vec<TextArea<'_>>)>,
        size: (u32, u32),
    ) -> Result<(), PrepareError> {
        self.clear();
        for (divisor, areas) in texts {
            let index = match self.parts.iter().position(|part| part.divisor == divisor) {
                Some(index) => index,
                None => {
                    self.parts.push(ReducedPart {
                        divisor,
                        viewport: Viewport::new(tools.device, tools.cache),
                        renderer: new_text_renderer(tools.atlas, tools.device),
                        picture: tools.pictures.picture(tools.device, size, divisor),
                        ready: false,
                    });
                    self.parts.len() - 1
                }
            };
            let part = &mut self.parts[index];
            if part.picture.target_size != size {
                part.picture = tools.pictures.picture(tools.device, size, divisor);
            }
            part.viewport
                .update(tools.queue, reduced_resolution(size, divisor));
            let outlines = tools.outlines;
            part.renderer.prepare_with_custom(
                tools.device,
                tools.queue,
                tools.fonts,
                tools.atlas,
                &part.viewport,
                areas,
                tools.swash,
                |request| outlines.rasterize(request),
            )?;
            part.ready = true;
        }
        Ok(())
    }

    pub(crate) fn has_text(&self) -> bool {
        self.parts.iter().any(|part| part.ready)
    }

    /// Draws the texts into their pictures.
    pub(crate) fn draw_pictures(
        &self,
        atlas: &TextAtlas,
        encoder: &mut wgpu::CommandEncoder,
    ) -> Result<(), RenderError> {
        for part in self.parts.iter().filter(|part| part.ready) {
            let mut rpass = part.picture.begin(encoder);
            part.renderer.render(atlas, &part.viewport, &mut rpass)?;
        }
        Ok(())
    }

    /// Puts the pictures on the target of `rpass`.
    pub(crate) fn render(&self, pictures: &ReducedPicturePass, rpass: &mut wgpu::RenderPass<'_>) {
        for part in self.parts.iter().filter(|part| part.ready) {
            pictures.draw(&part.picture, rpass);
        }
    }

    /// The pictures of the texts of this frame.
    #[cfg(test)]
    pub(crate) fn picture_views(&self) -> Vec<wgpu::TextureView> {
        let ready = self.parts.iter().filter(|part| part.ready);
        ready.map(|part| part.picture.view().clone()).collect()
    }

    pub(crate) fn clear(&mut self) {
        for part in &mut self.parts {
            part.ready = false;
        }
    }
}

pub(crate) fn reduced_resolution((width, height): (u32, u32), divisor: u32) -> Resolution {
    Resolution {
        width: width.div_ceil(divisor),
        height: height.div_ceil(divisor),
    }
}
