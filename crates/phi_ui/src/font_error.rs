use std::path::PathBuf;

use thiserror::Error;

/// A font file of the project that the interface cannot use.
#[derive(Debug, Error)]
pub enum UiFontError {
    #[error("cannot read the font file {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("the file {path} is not a TrueType or OpenType font")]
    NotAFont { path: PathBuf },
}
