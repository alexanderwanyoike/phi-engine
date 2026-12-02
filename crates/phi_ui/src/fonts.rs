use cosmic_text::Metrics;

use crate::{TextSize, UiViewport};

/// The resource that holds the fonts of the interface.
#[derive(Default)]
pub struct UiFonts;

impl UiFonts {
    /// The font size and line height in physical pixels of a text size token in this viewport.
    pub fn metrics(&self, _size: TextSize, _viewport: &UiViewport) -> Metrics {
        Metrics::new(1.0, 1.0)
    }
}
