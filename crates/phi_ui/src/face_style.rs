use cosmic_text::fontdb;
use serde::Serialize;

/// The slant of a font face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FaceStyle {
    Normal,
    Italic,
    Oblique,
}

impl std::fmt::Display for FaceStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Normal => "normal",
            Self::Italic => "italic",
            Self::Oblique => "oblique",
        })
    }
}

impl From<FaceStyle> for fontdb::Style {
    fn from(style: FaceStyle) -> Self {
        match style {
            FaceStyle::Normal => Self::Normal,
            FaceStyle::Italic => Self::Italic,
            FaceStyle::Oblique => Self::Oblique,
        }
    }
}

impl From<fontdb::Style> for FaceStyle {
    fn from(style: fontdb::Style) -> Self {
        match style {
            fontdb::Style::Normal => Self::Normal,
            fontdb::Style::Italic => Self::Italic,
            fontdb::Style::Oblique => Self::Oblique,
        }
    }
}
