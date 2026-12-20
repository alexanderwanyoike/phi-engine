use std::sync::Arc;

use cosmic_text::skrifa::prelude::{FontRef, LocationRef, MetadataProvider, Size};
use cosmic_text::{fontdb, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};

use crate::font_fallback::PhiFallback;
use crate::{
    FaceStyle, FontFace, FontPath, TextProps, TextSize, UiFontError, UiViewport, UnknownFont,
};

pub(crate) const REGULAR: &[u8] = include_bytes!("../fonts/HankenGrotesk-Regular.ttf");
const SEMI_BOLD: &[u8] = include_bytes!("../fonts/HankenGrotesk-SemiBold.ttf");
/// The license of the bundled font files. A copy of the engine with the fonts must include it.
pub const BUNDLED_FONT_LICENSE: &str = include_str!("../fonts/OFL.txt");

/// The family of both bundled font files.
pub(crate) const FAMILY: &str = "Hanken Grotesk";

// A fixed locale, so that text shapes the same on each computer.
const LOCALE: &str = "en-US";

const BUNDLED: &str = "the bundled interface font is a valid font with a cap height";

/// The resource that holds the fonts of the interface. It never reads the fonts of the computer,
/// so that text is the same on each system.
pub struct UiFonts {
    system: FontSystem,
    /// The project faces, in the order of phi.toml.
    faces: Vec<FontFace>,
    /// The height of a capital letter of the interface font, as a part of its em size.
    cap_height: f32,
    /// The distance from one line to the next, as a part of the em size.
    line_spacing: f32,
}

impl UiFonts {
    /// The fonts that come with Phi: Hanken Grotesk Regular and SemiBold.
    pub fn new() -> Self {
        Self::from_db(bundled_fonts(), Vec::new())
    }

    /// The fonts that come with Phi and the font files of a project, such as `phi.toml` lists,
    /// as their paths in the project and their bytes. The interface does not read files, so the
    /// desktop and the web give the fonts in the same way.
    pub fn with_fonts<'a>(
        fonts: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> Result<Self, UiFontError> {
        let mut db = bundled_fonts();
        let engine: Vec<_> = db.faces().cloned().collect();
        let mut faces: Vec<FontFace> = Vec::new();
        for (path, data) in fonts {
            let face = project_face(&mut db, path, data)?;
            if engine.iter().any(|engine| is_engine_face(engine, &face)) {
                return Err(UiFontError::EngineFace {
                    path: path.to_owned(),
                    weight: face.weight,
                    style: face.style,
                });
            }
            if let Some(other) = faces.iter().find(|other| face.is_same_face(other)) {
                return Err(UiFontError::SameFace {
                    path: path.to_owned(),
                    other: other.path.to_string(),
                    face: face.describe(),
                });
            }
            faces.push(face);
        }
        Ok(Self::from_db(db, faces))
    }

    fn from_db(db: fontdb::Database, faces: Vec<FontFace>) -> Self {
        let (cap_height, line_spacing) = face_metrics(REGULAR, 0).expect(BUNDLED);
        Self {
            system: FontSystem::new_with_locale_and_db_and_fallback(
                LOCALE.to_owned(),
                db,
                PhiFallback,
            ),
            faces,
            cap_height,
            line_spacing,
        }
    }

    /// The project faces, in the order of phi.toml.
    pub fn faces(&self) -> &[FontFace] {
        &self.faces
    }

    /// Accepts the path of a font file of phi.toml.
    ///
    /// # Errors
    ///
    /// Gives an error with the font paths of phi.toml for another path.
    pub fn check(&self, path: &FontPath) -> Result<(), UnknownFont> {
        if self.faces.iter().any(|face| face.path == *path) {
            Ok(())
        } else {
            Err(UnknownFont {
                path: path.clone(),
                known: self.faces.iter().map(|face| face.path.clone()).collect(),
            })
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

/// Loads a project font file that has one face, and gives that face.
fn project_face(
    db: &mut fontdb::Database,
    path: &str,
    data: &[u8],
) -> Result<FontFace, UiFontError> {
    let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(data.to_vec())));
    if ids.len() > 1 {
        return Err(UiFontError::ManyFaces {
            path: path.to_owned(),
            faces: ids.len(),
        });
    }
    let face = ids
        .first()
        .and_then(|&id| db.face(id))
        .ok_or_else(|| UiFontError::NotAFont {
            path: path.to_owned(),
        })?;
    let (cap_height, line_spacing) =
        face_metrics(data, face.index).ok_or_else(|| UiFontError::NoCapHeight {
            path: path.to_owned(),
        })?;
    Ok(FontFace {
        path: FontPath::new(path),
        family: face
            .families
            .first()
            .map(|(family, _)| family.clone())
            .unwrap_or_default(),
        weight: face.weight.0,
        style: face.style.into(),
        stretch: face.stretch.to_number(),
        cap_height,
        line_spacing,
    })
}

fn is_engine_face(engine: &fontdb::FaceInfo, face: &FontFace) -> bool {
    engine
        .families
        .iter()
        .any(|(family, _)| *family == face.family)
        && engine.weight.0 == face.weight
        && FaceStyle::from(engine.style) == face.style
        && engine.stretch.to_number() == face.stretch
}

/// The cap height and the line spacing of a face, as parts of its em size. A face with no cap
/// height in its OS/2 table gives the top of its H.
fn face_metrics(data: &[u8], index: u32) -> Option<(f32, f32)> {
    let face = FontRef::from_index(data, index).ok()?;
    let metrics = face.metrics(Size::unscaled(), LocationRef::default());
    let cap_height = metrics
        .cap_height
        .filter(|&height| height > 0.0)
        .or_else(|| {
            let glyph = face.charmap().map('H')?;
            let bounds = face
                .glyph_metrics(Size::unscaled(), LocationRef::default())
                .bounds(glyph)?;
            Some(bounds.y_max).filter(|&height| height > 0.0)
        })?;
    let em = f32::from(metrics.units_per_em);
    let line_spacing = (metrics.ascent - metrics.descent + metrics.leading) / em;
    Some((cap_height / em, line_spacing))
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
