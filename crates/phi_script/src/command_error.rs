use phi_scene::{SceneError, SceneLibraryError};
use thiserror::Error;

use crate::ui_command_error::UiCommandError;

/// A command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error("script spawn {local_id}: {source}")]
    SpawnCollider { local_id: i64, source: SceneError },
}
