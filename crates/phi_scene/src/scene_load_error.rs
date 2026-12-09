use std::path::PathBuf;

use thiserror::Error;

use crate::{SceneJsonError, ScenePhysicsError};

#[derive(Debug, Error)]
pub enum SceneLoadError {
    #[error("failed to parse scene JSON {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: SceneJsonError,
    },
    #[error("invalid scene physics in {path}: {source}")]
    Physics {
        path: PathBuf,
        #[source]
        source: ScenePhysicsError,
    },
}
