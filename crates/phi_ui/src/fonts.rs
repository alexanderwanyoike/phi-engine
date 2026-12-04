use std::sync::Arc;

use cosmic_text::skrifa::prelude::{FontRef, LocationRef, MetadataProvider, Size};
use cosmic_text::{fontdb, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};

use crate::{TextProps, TextSize, UiFontError, UiViewport};

pub(crate) const REGULAR: &[u8] = include_bytes!("../fonts/HankenGrotesk-Regular.ttf");
const SEMI_BOLD: &[u8] = include_bytes!("../fonts/HankenGrotesk-SemiBold.ttf");
/// The license of the bundled font files. A copy of the engine with the fonts must include it.
pub const BUNDLED_FONT_LICENSE: &str = include_str!("../fonts/OFL.txt");

/// The family of both bundled font files.
const FAMILY: &str = "Hanken Grotesk";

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
        Self::from_db(bundled_fonts())
    }

    /// The fonts that come with Phi and the font files of a project, such as `phi.toml` lists,
    /// as their paths in the project and their bytes. The interface does not read files, so the
    /// desktop and the web give the fonts in the same way.
    pub fn with_fonts<'a>(
        fonts: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> Result<Self, UiFontError> {
        let mut db = bundled_fonts();
        for (path, data) in fonts {
            let faces = db.len();
            db.load_font_data(data.to_vec());
            if db.len() == faces {
                return Err(UiFontError::NotAFont {
                    path: path.to_owned(),
                });
            }
        }
        Ok(Self::from_db(db))
    }

    fn from_db(db: fontdb::Database) -> Self {
        let metrics = FontRef::new(REGULAR)
            .expect(BUNDLED)
            .metrics(Size::unscaled(), LocationRef::default());
        let em = f32::from(metrics.units_per_em);
        let cap_height = metrics.cap_height.expect(BUNDLED) / em;
        let line_spacing = (metrics.ascent - metrics.descent + metrics.leading) / em;

        Self {
            system: FontSystem::new_with_locale_and_db(LOCALE.to_owned(), db),
            cap_height,
            line_spacing,
        }
    }

    /// The font size and line height in physical pixels of a text size token in this viewport.
    /// The font size comes from the cap height of the interface font, so its capital letters have the letter height of the token.
    pub fn metrics(&self, size: TextSize, viewport: &UiViewport) -> Metrics {
        let letter_height = size.letter_height() * viewport.scale() * viewport.text_scale;
        let font_size = letter_height / self.cap_height;
        Metrics::new(font_size, font_size * self.line_spacing)
    }

    /// The text of a text element in the fonts and metrics of its size token. It wraps at words.
    /// The layout shapes it in the width that it gives the element.
    pub fn text_buffer(&mut self, text: &TextProps, viewport: &UiViewport) -> Buffer {
        let metrics = self.metrics(text.size, viewport);
        let mut buffer = Buffer::new(&mut self.system, metrics);
        buffer.set_wrap(Wrap::Word);
        buffer.set_text(&text.content, &attrs(text.size), Shaping::Advanced, None);
        buffer
    }

    /// The font system that shapes and draws all interface text.
    pub fn system_mut(&mut self) -> &mut FontSystem {
        &mut self.system
    }
}

/// The font and weight of a text size token.
fn attrs(size: TextSize) -> Attrs<'static> {
    let weight = match size {
        TextSize::Body => Weight::NORMAL,
        TextSize::Heading | TextSize::Title => Weight::SEMIBOLD,
    };
    Attrs::new().family(Family::Name(FAMILY)).weight(weight)
}

fn bundled_fonts() -> fontdb::Database {
    let mut db = fontdb::Database::new();
    db.load_font_source(fontdb::Source::Binary(Arc::new(REGULAR)));
    db.load_font_source(fontdb::Source::Binary(Arc::new(SEMI_BOLD)));
    db
}

impl Default for UiFonts {
    fn default() -> Self {
        Self::new()
    }
}
