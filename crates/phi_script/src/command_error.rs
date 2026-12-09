use phi_scene::{PrefabPlacementError, SceneError, SceneLibraryError};
use thiserror::Error;

use crate::ui_command_error::UiCommandError;

/// A command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error("the scripts cannot find entity {0} for the shadow marker change")]
    MissingShadowMarkerEntity(i64),
    #[error(transparent)]
    SceneCommand(#[from] SceneError),
    #[error("the scripts cannot load the scene assets: {0}")]
    SceneAssets(#[from] PrefabPlacementError),
}
