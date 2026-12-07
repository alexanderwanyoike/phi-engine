use std::collections::BTreeMap;
use std::path::Path;

use crate::font_files::read_font_files;
use crate::prefab_files::read_prefab_files;
use crate::project::{parse_manifest, ProjectError, ProjectManifest, MANIFEST_FILE};
use crate::scene_files::read_scene_files;

/// The manifest, scene and prefab text, and font bytes of a project, by project path.
#[derive(Debug, Clone)]
pub struct ProjectSources {
    pub manifest_text: String,
    pub manifest: ProjectManifest,
    pub scenes: BTreeMap<String, String>,
    pub prefabs: BTreeMap<String, String>,
    pub fonts: BTreeMap<String, Vec<u8>>,
}

impl ProjectSources {
    pub fn read(project_dir: &Path) -> Result<Self, ProjectError> {
        let manifest_path = project_dir.join(MANIFEST_FILE);
        let manifest_text =
            std::fs::read_to_string(&manifest_path).map_err(|source| ProjectError::Io {
                path: manifest_path,
                source,
            })?;
        let manifest = parse_manifest(&manifest_text)?;
        let scenes = read_scene_files(project_dir, &manifest.project.entry_scene)?;
        let prefabs = read_prefab_files(project_dir)?;
        let fonts = read_font_files(project_dir, &manifest.ui.fonts)?;
        Ok(Self {
            manifest_text,
            manifest,
            scenes,
            prefabs,
            fonts,
        })
    }
}
