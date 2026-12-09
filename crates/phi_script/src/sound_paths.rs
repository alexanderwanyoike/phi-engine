use std::collections::BTreeSet;

use phi_asset::{AssetKind, AssetPath};

/// Sound files that exist in the project inventory, whether or not their data is loaded.
#[derive(Debug, Clone, Default)]
pub struct SoundPaths {
    paths: BTreeSet<String>,
    revision: u64,
}

impl SoundPaths {
    /// Takes the sound files from a project file list.
    pub fn new(paths: impl IntoIterator<Item = String>) -> Self {
        let mut inventory = Self::default();
        inventory.replace(paths);
        inventory
    }

    /// Replaces the inventory when the file list changes.
    pub fn replace(&mut self, paths: impl IntoIterator<Item = String>) {
        let paths = paths
            .into_iter()
            .filter(|path| {
                AssetPath::new(path).is_ok_and(|asset| {
                    asset.label().is_none()
                        && asset.file().as_str() == path
                        && asset.kind() == Ok(AssetKind::Sound)
                })
            })
            .collect();
        if paths != self.paths {
            self.paths = paths;
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// True when the project lists this sound file.
    pub fn contains(&self, path: &str) -> bool {
        self.paths.contains(path)
    }

    pub(crate) fn paths(&self) -> &BTreeSet<String> {
        &self.paths
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}
