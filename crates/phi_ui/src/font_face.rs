use cosmic_text::Stretch;

use crate::{FaceStyle, FontPath};

/// One face of a project font file.
#[derive(Debug, Clone, PartialEq)]
pub struct FontFace {
    pub path: FontPath,
    pub family: String,
    pub weight: u16,
    pub style: FaceStyle,
    /// The stretch of the face, from the OS/2 width class.
    pub stretch: Stretch,
    /// The height of a capital letter, as a part of the em size.
    pub cap_height: f32,
    /// The distance from one line to the next, as a part of the em size.
    pub line_spacing: f32,
}

impl FontFace {
    /// Tells if both faces have the family, weight, style and stretch that select a face.
    pub fn is_same_face(&self, other: &Self) -> bool {
        self.has_face(&other.family, other.weight, other.style, other.stretch)
    }

    /// Tells if the face has this family, weight, style and stretch.
    pub(crate) fn has_face(
        &self,
        family: &str,
        weight: u16,
        style: FaceStyle,
        stretch: Stretch,
    ) -> bool {
        self.family == family
            && self.weight == weight
            && self.style == style
            && self.stretch == stretch
    }

    /// The family, weight, style and stretch in words, such as
    /// `Exo 2, weight 400, normal style, normal stretch`.
    pub fn describe(&self) -> String {
        format!(
            "{}, weight {}, {} style, {} stretch",
            self.family,
            self.weight,
            self.style,
            stretch_name(self.stretch)
        )
    }
}

/// The CSS name of a stretch.
fn stretch_name(stretch: Stretch) -> &'static str {
    match stretch {
        Stretch::UltraCondensed => "ultra-condensed",
        Stretch::ExtraCondensed => "extra-condensed",
        Stretch::Condensed => "condensed",
        Stretch::SemiCondensed => "semi-condensed",
        Stretch::Normal => "normal",
        Stretch::SemiExpanded => "semi-expanded",
        Stretch::Expanded => "expanded",
        Stretch::ExtraExpanded => "extra-expanded",
        Stretch::UltraExpanded => "ultra-expanded",
    }
}
