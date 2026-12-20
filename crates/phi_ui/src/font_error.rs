use thiserror::Error;

use crate::fonts::FAMILY;
use crate::FaceStyle;

/// A font file of the project that the interface cannot use.
#[derive(Debug, Error)]
pub enum UiFontError {
    #[error("the file {path} is not a TrueType or OpenType font")]
    NotAFont { path: String },
    #[error(
        "{path} has {faces} faces. Phi needs one face for each font file. Use a TTF or OTF file \
         for each face."
    )]
    ManyFaces { path: String, faces: usize },
    #[error(
        "{path} has the same face as the engine font {FAMILY}, weight {weight}, {style} style. \
         Remove it from [ui] fonts."
    )]
    EngineFace {
        path: String,
        weight: u16,
        style: FaceStyle,
    },
    #[error("{path} has no cap height and no glyph H, so Phi cannot size its text.")]
    NoCapHeight { path: String },
    #[error("{path} has the same face as {other}: {face}.")]
    SameFace {
        path: String,
        other: String,
        face: String,
    },
}
