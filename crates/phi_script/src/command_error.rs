use phi_scene::{PrefabLibraryError, SceneError, SceneLibraryError};
use thiserror::Error;

use crate::script_rotation::RotationError;
use crate::ui_command_error::UiCommandError;

/// An error reported from a script command. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error("{0}")]
    Lifecycle(String),
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error(transparent)]
    Rotation(#[from] RotationError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error(transparent)]
    WorldPosition(#[from] SceneError),
    #[error("the world position cannot be set for unknown script entity {0}")]
    UnknownTransformEntity(i64),
    #[error("the parent cannot be set for unknown script entity {0}")]
    UnknownHierarchyEntity(i64),
    #[error("the parent {0} does not exist or was despawned")]
    UnknownParent(i64),
    #[error(transparent)]
    PrefabLibrary(#[from] PrefabLibraryError),
    #[error("spawn_prefab {path} needs {expected} local IDs, but got {actual}")]
    PrefabIdCount {
        path: String,
        expected: usize,
        actual: usize,
    },
    #[error("spawn_prefab needs distinct unused negative local IDs; got {0}")]
    PrefabLocalId(i64),
    #[error("set_world_position needs exactly one of position2d and position3d")]
    WorldPositionDimensions,
}
