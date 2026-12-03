use thiserror::Error;

/// A font file of the project that the interface cannot use.
#[derive(Debug, Error)]
pub enum UiFontError {
    #[error("the file {path} is not a TrueType or OpenType font")]
    NotAFont { path: String },
}
