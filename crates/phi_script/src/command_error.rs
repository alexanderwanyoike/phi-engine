use phi_scene::{PrefabPlacementError, SceneLibraryError, SpriteAssetError};
use thiserror::Error;

use crate::ui_command_error::UiCommandError;

/// A command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error(transparent)]
    Sprite(#[from] SpriteAssetError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error("the scripts cannot load the scene assets: {0}")]
    SceneAssets(#[from] PrefabPlacementError),
}
