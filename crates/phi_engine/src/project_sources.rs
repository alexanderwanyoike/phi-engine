use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::asset_files::read_asset_paths;
use crate::font_files::read_font_files;
use crate::project::{parse_manifest, ProjectError, ProjectManifest, MANIFEST_FILE};
use crate::scene_files::read_scene_files;

/// The project files in a folder: the text of `phi.toml` and of each scene, and the bytes of
/// each listed font file and the paths of the asset files.
#[derive(Debug, Clone)]
pub struct ProjectSources {
    pub manifest_text: String,
    pub manifest: ProjectManifest,
    pub scenes: BTreeMap<String, String>,
    pub fonts: BTreeMap<String, Vec<u8>>,
    pub assets: BTreeSet<String>,
}

impl ProjectSources {
    pub fn read(project_dir: &Path) -> Result<Self, ProjectError> {
        let (manifest_text, manifest) = Self::read_manifest(project_dir)?;
        let scenes = read_scene_files(project_dir, &manifest.project.entry_scene)?;
        let fonts = read_font_files(project_dir, &manifest.ui.fonts)?;
        let assets = read_asset_paths(project_dir)?;
        Ok(Self {
            manifest_text,
            manifest,
            scenes,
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
