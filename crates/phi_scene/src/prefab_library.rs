use std::collections::BTreeMap;

use thiserror::Error;

use crate::{PrefabDocument, ProjectPath, ProjectPathError};

/// Holds the project prefabs by path, with `/` between path parts.
#[derive(Debug, Clone, Default)]
pub struct PrefabLibrary {
    prefabs: BTreeMap<String, PrefabDocument>,
}

impl PrefabLibrary {
    /// Makes a library from prefabs keyed by normalized project paths.
    #[must_use]
    pub fn new(prefabs: BTreeMap<String, PrefabDocument>) -> Self {
        Self { prefabs }
    }

    /// Finds a prefab by its project path.
    ///
    /// # Errors
    ///
    /// Gives an error if the path is outside the project or has no prefab.
    pub fn get(&self, path: &str) -> Result<&PrefabDocument, PrefabLibraryError> {
        let path = ProjectPath::new(path)?;
        self.prefabs
            .get(path.as_str())
            .ok_or_else(|| PrefabLibraryError::Missing(path.as_str().to_owned()))
    }
}

/// The path of a requested prefab is invalid or absent from the project.
#[derive(Debug, Error)]
pub enum PrefabLibraryError {
    #[error(transparent)]
    NotInProject(#[from] ProjectPathError),
    #[error("the project has no prefab file {0}")]
    Missing(String),
}
