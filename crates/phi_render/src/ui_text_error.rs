use thiserror::Error;

/// A failure to draw the text of the interface.
#[derive(Debug, Error)]
pub(crate) enum UiTextError {
    #[error("cannot add the glyphs to the glyph atlas: {0}")]
    Prepare(#[from] glyphon::PrepareError),
    #[error("cannot draw the text: {0}")]
    Render(#[from] glyphon::RenderError),
}
