use phi_ui::ElementId;
use thiserror::Error;

/// A failure to draw the text of the interface.
#[derive(Debug, Error)]
pub(crate) enum UiTextError {
    #[error("cannot add the glyphs to the glyph atlas: {0}")]
    Prepare(#[from] glyphon::PrepareError),
    #[error("cannot draw the text: {0}")]
    Render(#[from] glyphon::RenderError),
    #[error("the frame has no shaped text for the text element {0}")]
    MissingText(ElementId),
    #[error("the interface has text, but the renderer has no UiFonts")]
    NoFonts,
    #[error("the interface pass has no pipelines for the target format {0:?}")]
    NoPipelines(wgpu::TextureFormat),
}
