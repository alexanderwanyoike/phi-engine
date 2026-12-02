use std::collections::BTreeMap;
use std::path::Path;

use crate::project::{parse_manifest, ProjectError, ProjectManifest, MANIFEST_FILE};
use crate::scene_files::read_scene_files;

/// The text of the project files in a folder: `phi.toml` and each scene by project path.
#[derive(Debug, Clone)]
pub struct ProjectSources {
    pub manifest_text: String,
    pub manifest: ProjectManifest,
    pub scenes: BTreeMap<String, String>,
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
        Ok(Self {
            manifest_text,
            manifest,
            scenes,
        })
    }
}
