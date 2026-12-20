use thiserror::Error;

use crate::{AssetKind, AssetPath};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReadError {
    #[error("the file is not in the project")]
    Missing,
    #[error("cannot read the file: {0}")]
    Io(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssetError {
    #[error("{path}: the file is not in the project")]
    Missing { path: String },
    #[error("{path}: cannot read the file: {cause}")]
    Read { path: String, cause: String },
    #[error("{path}: the file is not a valid {kind:?}: {cause}")]
    Parse {
        path: String,
        kind: AssetKind,
        cause: String,
    },
    #[error("{path}: the file has no part {label}. It has {known}")]
    UnknownLabel {
        path: String,
        label: String,
        known: String,
    },
    #[error("{path}: the file needs the glTF extension {extension}, which Phi does not support")]
    UnsupportedExtension { path: String, extension: String },
    /// A valid file of a form that Phi does not read. `cause` tells the user how to export it.
    #[error("{path}: {cause}")]
    Unsupported { path: String, cause: String },
    #[error("{path}: no loader is registered for the file")]
    NoLoader { path: String },
    #[error("{path}: the asset has a different type")]
    WrongType { path: String },
    #[error("{path}: {cause}")]
    InvalidOutput { path: String, cause: String },
}

impl ReadError {
    pub(crate) fn at(self, path: &AssetPath) -> AssetError {
        match self {
            Self::Missing => AssetError::Missing {
                path: path.to_string(),
            },
            Self::Io(cause) => AssetError::Read {
                path: path.to_string(),
                cause,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadState {
    Loading,
    Ready,
    Failed(AssetError),
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WaitError {
    #[error(transparent)]
    Failed(AssetError),
    #[error("{0}: the asset was not requested")]
    NotRequested(AssetPath),
    #[error("the asset loads did not end in {0:?}")]
    Timeout(std::time::Duration),
}
