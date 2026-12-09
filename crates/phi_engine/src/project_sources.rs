use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::asset_files::{read_asset_bytes, read_asset_paths};
use crate::font_files::read_font_files;
use crate::prefab_files::read_prefab_files;
use crate::project::{parse_manifest, ProjectError, ProjectManifest, MANIFEST_FILE};
use crate::scene_files::read_scene_files;

/// The manifest, scene and prefab text, font bytes and asset paths of a project.
#[derive(Debug, Clone)]
pub struct ProjectSources {
    pub manifest_text: String,
    pub manifest: ProjectManifest,
    pub scenes: BTreeMap<String, String>,
    pub prefabs: BTreeMap<String, String>,
    pub fonts: BTreeMap<String, Vec<u8>>,
    pub assets: BTreeSet<String>,
}

impl ProjectSources {
    pub fn read(project_dir: &Path) -> Result<Self, ProjectError> {
        let mut sources = Self::read_without_prefabs(project_dir)?;
        sources.prefabs = read_prefab_files(project_dir)?;
        Ok(sources)
    }

    /// Reads a file from the asset inventory, including valid aliases inside the asset folder.
    pub fn read_asset(&self, project_dir: &Path, path: &str) -> Result<Vec<u8>, ProjectError> {
        if !self.assets.contains(path) {
            return Err(ProjectError::Io {
                path: project_dir.join(path),
                source: std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "asset is not in the project inventory",
                ),
            });
        }
        read_asset_bytes(project_dir, path)
    }

    /// Reads the manifest, scenes, fonts and asset paths without opening prefab files.
    ///
    /// # Errors
    ///
    /// Gives an error when a required file cannot be read or the manifest is invalid.
    pub fn read_without_prefabs(project_dir: &Path) -> Result<Self, ProjectError> {
        let (manifest_text, manifest) = Self::read_manifest(project_dir)?;
        let scenes = read_scene_files(project_dir, &manifest.project.entry_scene)?;
        let fonts = read_font_files(project_dir, &manifest.ui.fonts)?;
        let assets = read_asset_paths(project_dir)?;
        Ok(Self {
            manifest_text,
            manifest,
            scenes,
            prefabs: BTreeMap::new(),
            fonts,
            assets,
        })
    }

    pub(crate) fn read_manifest(
        project_dir: &Path,
    ) -> Result<(String, ProjectManifest), ProjectError> {
        let manifest_path = project_dir.join(MANIFEST_FILE);
        let manifest_text =
            std::fs::read_to_string(&manifest_path).map_err(|source| ProjectError::Io {
                path: manifest_path,
                source,
            })?;
        let manifest = parse_manifest(&manifest_text)?;
        Ok((manifest_text, manifest))
    }
}
