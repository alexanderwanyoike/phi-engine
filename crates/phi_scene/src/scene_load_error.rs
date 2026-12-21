use std::path::PathBuf;

use thiserror::Error;

use crate::{JsonFileError, ScenePhysicsError};

#[derive(Debug, Error)]
pub enum SceneLoadError {
    #[error("failed to parse scene JSON {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: JsonFileError,
    },
    #[error("invalid scene physics in {path}: {source}")]
    Physics {
        path: PathBuf,
        #[source]
        source: ScenePhysicsError,
    },
}
