use thiserror::Error;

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
    #[error("{path} has the same face as {other}: {face}.")]
    SameFace {
        path: String,
        other: String,
        face: String,
    },
}
