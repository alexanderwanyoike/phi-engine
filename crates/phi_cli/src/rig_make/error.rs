use std::io;
use std::path::PathBuf;

use phi_engine::animation::SamplingError;
use phi_engine::asset::{AssetPathError, WaitError};
use phi_engine::scene::{ScenePhysicsError, PHYSICS_RIG_SCENE_VERSION};
use phi_engine::ProjectError;
use thiserror::Error;

/// Each reason that `phi rig make` writes no rig. The prefab file stays as it was.
#[derive(Debug, Error)]
pub enum RigMakeError {
    #[error("{0}")]
    Arguments(String),
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0} is not in a project folder with a phi.toml")]
    NoProject(PathBuf),
    #[error(transparent)]
    Project(#[from] ProjectError),
    #[error("ragdolls are off. Set ragdoll = true in [plugins] of phi.toml.")]
    RagdollsOff,
    #[error("the project has no prefab {0}")]
    NoPrefab(String),
    #[error("prefab {prefab}: {cause}")]
    Prefab { prefab: String, cause: String },
    #[error("{}", old_version_text(prefab, *version))]
    OldVersion { prefab: String, version: u64 },
    #[error("{0} has no model node")]
    NoModelNode(String),
    #[error("{prefab} has more than one model node: {names}. Give one with --node.")]
    ModelNodes { prefab: String, names: String },
    #[error("{prefab} has no model node {name}.{hint}")]
    UnknownNode {
        prefab: String,
        name: String,
        hint: String,
    },
    #[error("{prefab} has more than one model node with the name {name}: {paths}")]
    NodeName {
        prefab: String,
        name: String,
        paths: String,
    },
    #[error("{node} in {prefab} already has a physics_rig. phi rig make does not write over it.")]
    HasRig { node: String, prefab: String },
    #[error(transparent)]
    AssetPath(#[from] AssetPathError),
    #[error(transparent)]
    Asset(#[from] WaitError),
    #[error("{model} has no bone {name}.{hint}")]
    UnknownBone {
        model: String,
        name: String,
        hint: String,
    },
    #[error("--bones has {0} two times")]
    RepeatedBone(String),
    #[error("{0} has no child bone along +Y, so its length is not known. Add its part by hand.")]
    NoChildAlongY(String),
    #[error("cannot read the clips of the model: {0}")]
    Clip(#[from] SamplingError),
    #[error(transparent)]
    Rig(#[from] ScenePhysicsError),
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// The steps to the version of `physics_rig` for a prefab. The command does not change the
/// version, because the step to it changes the meaning of some fields.
fn old_version_text(prefab: &str, version: u64) -> String {
    let needed = PHYSICS_RIG_SCENE_VERSION;
    let mut text = format!(
        "{prefab} has version {version}, and physics_rig needs version {needed}. Set \"version\": \
         {needed} in the file. A shape sprite with no image then fills a half size of 1, unless its \
         shape_half_size is 0.82."
    );
    if version < 22 {
        text.push_str(
            " Also move the clear_color of each texture_camera2d into clear, as \"clear\": { \
             \"color\": [...] }.",
        );
    }
    text
}

/// The ` Did you mean ...?` after an unknown name, or nothing.
pub(super) fn hint(nearest: Option<&str>) -> String {
    nearest
        .map(|name| format!(" Did you mean {name}?"))
        .unwrap_or_default()
}
