use std::collections::BTreeMap;

use thiserror::Error;

use crate::{check_scene_file, ProjectPath, ProjectPathError, SceneDocument, SceneFileError};

/// The resource that holds the scenes of the project by their path in the project, with `/`
/// between the parts, as in `phi.toml`.
#[derive(Debug, Clone, Default)]
pub struct SceneLibrary {
    scenes: BTreeMap<String, SceneDocument>,
}

impl SceneLibrary {
    pub fn new(scenes: BTreeMap<String, SceneDocument>) -> Self {
        Self { scenes }
    }

    /// Finds a scene. The path must be a path in the project to a `.scn` file, as for
    /// `scene.load` in RPC.
    pub fn get(&self, path: &str) -> Result<&SceneDocument, SceneLibraryError> {
        let path = ProjectPath::new(path)?;
        check_scene_file(path.as_str())?;
        self.scenes
            .get(path.as_str())
            .ok_or_else(|| SceneLibraryError::Missing(path.as_str().to_owned()))
    }
}

#[derive(Debug, Error)]
pub enum SceneLibraryError {
    #[error(transparent)]
    NotInProject(#[from] ProjectPathError),
    #[error(transparent)]
    NotASceneFile(#[from] SceneFileError),
    #[error("the project has no scene file {0}")]
    Missing(String),
}
