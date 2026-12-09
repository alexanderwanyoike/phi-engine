use phi_scene::{PrefabLibraryError, PrefabPlacementError, SceneError, SceneLibraryError};
use thiserror::Error;

use crate::script_rotation::RotationError;
use crate::ui_command_error::UiCommandError;

/// A command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error("the scripts cannot preload assets: {0}")]
    AssetPreload(#[from] crate::asset_preload::AssetPreloadError),
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error(transparent)]
    Rotation(#[from] RotationError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error("the scripts cannot find entity {0} for the shadow marker change")]
    MissingShadowMarkerEntity(i64),
    #[error(transparent)]
    SceneCommand(#[from] SceneError),
    #[error("the scripts cannot load the scene assets: {0}")]
    SceneAssets(#[from] PrefabPlacementError),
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
