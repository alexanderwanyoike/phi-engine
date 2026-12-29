use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use thiserror::Error;

use crate::{PrefabDocument, ProjectPath, ProjectPathError};

/// Holds the project prefabs by path, with `/` between path parts.
#[derive(Debug, Clone)]
pub struct PrefabLibrary {
    revision: u64,
    prefabs: BTreeMap<String, Arc<PrefabDocument>>,
}

impl Default for PrefabLibrary {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            revision: NEXT.fetch_add(1, Ordering::Relaxed),
            prefabs: BTreeMap::new(),
        }
    }
}

impl PrefabLibrary {
    /// Identifies this immutable library and its clones. The number is not stable between runs.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Makes a library from prefabs keyed by project paths.
    ///
    /// # Errors
    ///
    /// Gives an error if a key is not a `.pfb` path under `prefabs/` or repeats a normalized key.
    pub fn new(prefabs: BTreeMap<String, PrefabDocument>) -> Result<Self, PrefabLibraryError> {
        let mut normalized = BTreeMap::new();
        for (path, prefab) in prefabs {
            let project_path = ProjectPath::new(&path)?;
            // The error names the key as the project gave it.
            check_prefab_file(&project_path)
                .map_err(|_| PrefabLibraryError::NotAPrefab(path.clone()))?;
            let key = project_path.as_str().to_owned();
            if normalized.insert(key.clone(), Arc::new(prefab)).is_some() {
                return Err(PrefabLibraryError::Duplicate(key));
            }
        }
        Ok(Self {
            prefabs: normalized,
            ..Self::default()
        })
    }

    /// A new library whose prefab `path` has the `physics_rig` fields of the saved file, or `None`
    /// if no rig changed. The other fields stay, so a save cannot bring an asset that is not
    /// loaded.
    pub(crate) fn with_rigs_of(&self, path: &ProjectPath, saved: &PrefabDocument) -> Option<Self> {
        let mut prefab = self.prefabs.get(path.as_str())?.as_ref().clone();
        if !prefab.take_rigs_from(saved) {
            return None;
        }
        let mut prefabs = self.prefabs.clone();
        prefabs.insert(path.as_str().to_owned(), Arc::new(prefab));
        Some(Self {
            prefabs,
            ..Self::default()
        })
    }

    /// The project paths and their prefabs, in path order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &PrefabDocument)> {
        self.prefabs
            .iter()
            .map(|(path, prefab)| (path.as_str(), prefab.as_ref()))
    }

    /// Finds a prefab by its project path.
    ///
    /// # Errors
    ///
    /// Gives an error if the path is outside the project or has no prefab.
    pub fn get(&self, path: &str) -> Result<&PrefabDocument, PrefabLibraryError> {
        self.resolve(path).map(|(_, prefab)| prefab.as_ref())
    }

    pub(crate) fn resolve(
        &self,
        path: &str,
    ) -> Result<(ProjectPath, &Arc<PrefabDocument>), PrefabLibraryError> {
        let path = ProjectPath::new(path)?;
        let prefab = self
            .prefabs
            .get(path.as_str())
            .ok_or_else(|| PrefabLibraryError::Missing(path.as_str().to_owned()))?;
        Ok((path, prefab))
    }
}

/// Accepts a `.pfb` path under `prefabs/`.
///
/// # Errors
///
/// Gives [`PrefabLibraryError::NotAPrefab`] for another path.
pub fn check_prefab_file(path: &ProjectPath) -> Result<(), PrefabLibraryError> {
    let file = path.as_path();
    if file.starts_with("prefabs") && file.extension().is_some_and(|ext| ext == "pfb") {
        Ok(())
    } else {
        Err(PrefabLibraryError::NotAPrefab(path.as_str().to_owned()))
    }
}

/// A prefab path is invalid, repeated, or absent from the project.
#[derive(Debug, Error)]
pub enum PrefabLibraryError {
    #[error(transparent)]
    NotInProject(#[from] ProjectPathError),
    #[error("'{0}' is not a prefab path. Use a .pfb file in prefabs/")]
    NotAPrefab(String),
    #[error("the project has more than one prefab file with path {0}")]
    Duplicate(String),
    #[error("the project has no prefab file {0}")]
    Missing(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_prefabs_that_no_scene_places() {
        let prefab = serde_json::from_str(r#"{"version":4,"root":{"name":"Tree"}}"#).unwrap();
        let library =
            PrefabLibrary::new(BTreeMap::from([("prefabs/tree.pfb".into(), prefab)])).unwrap();
        let paths: Vec<_> = library.iter().map(|(path, _)| path).collect();
        assert_eq!(paths, ["prefabs/tree.pfb"]);
    }
}
