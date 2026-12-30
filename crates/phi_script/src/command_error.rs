use phi_render::DisplayError;
use phi_scene::{
    PrefabLibraryError, PrefabPlacementError, SceneError, SceneLibraryError, SpriteAssetError,
};
use thiserror::Error;

use crate::script_rotation::RotationError;
use crate::script_saves::SaveCommandError;
use crate::script_sounds::SoundCommandError;
use crate::ui_command_error::UiCommandError;

/// An error reported from a script command. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error("invalid {op} command: {source}")]
    Payload {
        op: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid animation source: {0}")]
    AnimationSource(#[source] phi_asset::AssetPathError),
    #[error("the scripts cannot animate unknown entity {0}")]
    UnknownAnimationEntity(i64),
    #[error("the scripts cannot change the particles of unknown entity {0}")]
    UnknownParticlesEntity(i64),
    #[error("{0}")]
    Lifecycle(String),
    #[error("the scripts cannot preload assets: {0}")]
    AssetPreload(#[from] crate::asset_preload::AssetPreloadError),
    #[error(transparent)]
    Ui(#[from] UiCommandError),
    #[error(transparent)]
    Rotation(#[from] RotationError),
    #[error(transparent)]
    Mutation(#[from] SceneError),
    #[error("script spawn {local_id}: {source}")]
    SpawnPhysics { local_id: i64, source: SceneError },
    #[error("script spawn {local_id} particles: {source}")]
    SpawnParticles {
        local_id: i64,
        source: Box<CommandError>,
    },
    #[error("the scripts cannot apply an impulse to unknown entity {0}")]
    UnknownImpulseBody(i64),
    #[error("the scripts cannot start or stop the ragdoll of unknown entity {0}")]
    UnknownRigModel(i64),
    #[error("the scripts cannot change the cloth of unknown entity {0}")]
    UnknownClothModel(i64),
    #[error("the scripts cannot reset physics interpolation for unknown entity {0}")]
    UnknownInterpolationBody(i64),
    #[error(transparent)]
    Sprite(#[from] SpriteAssetError),
    #[error(transparent)]
    Sound(#[from] SoundCommandError),
    #[error("the scripts cannot play a pulse: {0}")]
    Vibration(#[from] phi_input::VibrationError),
    #[error("the scripts cannot set the vibration strength: {0}")]
    VibrationStrength(#[source] phi_input::VibrationError),
    #[error("the scripts cannot change a save: {0}")]
    Save(#[from] SaveCommandError),
    #[error(
        "the scripts cannot save or reset the settings, because this app has no SettingsActions"
    )]
    NoSettingsActions,
    #[error("the scripts cannot change the display: {0}")]
    Display(#[from] DisplayError),
    #[error("the scripts cannot change the scene: {0}")]
    Scene(#[from] SceneLibraryError),
    #[error("the scripts cannot set post-process settings: {0}")]
    PostProcess(#[source] SceneError),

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
    #[error("the scripts cannot find entity {0} for the shadow marker change")]
    MissingShadowMarkerEntity(i64),
    #[error("the scripts cannot load the scene assets: {0}")]
    SceneAssets(#[from] PrefabPlacementError),
}
