use std::sync::Arc;

use cosmic_text::{fontdb, ttf_parser, FontSystem, Metrics};

use crate::{TextSize, UiViewport};

const REGULAR: &[u8] = include_bytes!("../fonts/HankenGrotesk-Regular.ttf");
const SEMI_BOLD: &[u8] = include_bytes!("../fonts/HankenGrotesk-SemiBold.ttf");

// A fixed locale, so that text shapes the same on each computer.
const LOCALE: &str = "en-US";

const BUNDLED: &str = "the bundled interface font is a valid font with a cap height";

/// The resource that holds the fonts of the interface. It never reads the fonts of the computer,
/// so that text is the same on each system.
pub struct UiFonts {
    system: FontSystem,
    /// The height of a capital letter of the interface font, as a part of its em size.
    cap_height: f32,
    /// The distance from one line to the next, as a part of the em size.
    line_spacing: f32,
}

impl UiFonts {
    /// The fonts that come with Phi: Hanken Grotesk Regular and SemiBold.
    pub fn new() -> Self {
        let mut db = fontdb::Database::new();
        db.load_font_source(fontdb::Source::Binary(Arc::new(REGULAR)));
        db.load_font_source(fontdb::Source::Binary(Arc::new(SEMI_BOLD)));

        let face = ttf_parser::Face::parse(REGULAR, 0).expect(BUNDLED);
        let em = f32::from(face.units_per_em());
        let cap_height = f32::from(face.capital_height().expect(BUNDLED)) / em;
        let line_spacing = f32::from(face.ascender() - face.descender() + face.line_gap()) / em;

        Self {
            system: FontSystem::new_with_locale_and_db(LOCALE.to_owned(), db),
            cap_height,
            line_spacing,
        }
    }

    /// The font size and line height in physical pixels of a text size token in this viewport.
    /// The font size gives capital letters the height of the token, so another font keeps the minimum.
    pub fn metrics(&self, size: TextSize, viewport: &UiViewport) -> Metrics {
        let letter_height = size.letter_height() * viewport.scale() * viewport.text_scale;
        let font_size = letter_height / self.cap_height;
        Metrics::new(font_size, font_size * self.line_spacing)
    }

    /// The font system that shapes and draws all interface text.
    pub fn system_mut(&mut self) -> &mut FontSystem {
        &mut self.system
    }
}

impl Default for UiFonts {
    fn default() -> Self {
        Self::new()
    }
}
