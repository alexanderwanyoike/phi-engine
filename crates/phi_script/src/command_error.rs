use phi_scene::{SceneError, SceneLibraryError};
use thiserror::Error;

use crate::script_rotation::RotationError;
use crate::ui_command_error::UiCommandError;

/// A command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error(transparent)]
    Rotation(#[from] RotationError),
    #[error(transparent)]
    Mutation(#[from] SceneError),
    #[error("script spawn {local_id}: {source}")]
    SpawnPhysics { local_id: i64, source: SceneError },
    #[error("the scripts cannot apply an impulse to unknown entity {0}")]
    UnknownImpulseBody(i64),
    #[error("the scripts cannot reset physics interpolation for unknown entity {0}")]
    UnknownInterpolationBody(i64),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
}
