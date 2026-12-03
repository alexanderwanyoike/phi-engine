use cosmic_text::{Buffer, FontSystem};
use taffy::prelude::{AvailableSpace, Size};

/// The taffy measure function of a text element: the size of its shaped text in physical pixels
/// when the layout gives it this space.
pub(crate) fn measure_text(
    buffer: &mut Buffer,
    system: &mut FontSystem,
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
) -> Size<f32> {
    let wrap_width = known.width.or(match available.width {
        AvailableSpace::Definite(width) => Some(width),
        // The buffer wraps at words, so no width gives the widest word, which is the min-content width.
        AvailableSpace::MinContent => Some(0.0),
        AvailableSpace::MaxContent => None,
    });
    let (width, height) = shape(buffer, system, wrap_width);
    Size {
        // Rounded up, so that the element, which taffy rounds to whole pixels, holds its widest line.
        width: known.width.unwrap_or(width.ceil()),
        height: known.height.unwrap_or(height),
    }
}

/// Wraps and shapes the text in this width, and gives the width of its widest line and its height.
pub(crate) fn shape(
    buffer: &mut Buffer,
    system: &mut FontSystem,
    width: Option<f32>,
) -> (f32, f32) {
    buffer.set_size(system, width, None);
    buffer.shape_until_scroll(system, false);
    shaped_size(buffer)
}

/// The width of the widest line and the height of a shaped text.
pub(crate) fn shaped_size(buffer: &Buffer) -> (f32, f32) {
    let line_height = buffer.metrics().line_height;
    buffer
        .layout_runs()
        .fold((0.0, 0.0), |(width, height), run| {
            (width.max(run.line_w), height + line_height)
        })
}
