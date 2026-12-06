use std::collections::BTreeMap;
use std::path::Path;

use crate::project::ProjectError;

pub(crate) const SCENE_SUFFIX: &str = ".scene.json";

/// Reads the scene files of a project folder: each `.scene.json` file in the folder of the
/// entry scene. The keys are paths in the project, with `/` between the parts, as in `phi.toml`.
pub(crate) fn read_scene_files(
    project_dir: &Path,
    entry_scene: &str,
) -> Result<BTreeMap<String, String>, ProjectError> {
    let folder = entry_scene
        .rsplit_once('/')
        .map_or("", |(folder, _)| folder);
    let folder_path = project_dir.join(folder);
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Io { path, source }
    };

    let mut scenes = BTreeMap::new();
    for entry in std::fs::read_dir(&folder_path).map_err(io_error(&folder_path))? {
        let entry = entry.map_err(io_error(&folder_path))?;
        let file_name = entry.file_name();
        let Some(name) = file_name
            .to_str()
            .filter(|name| name.ends_with(SCENE_SUFFIX))
        else {
            continue;
        };
        let text = std::fs::read_to_string(entry.path()).map_err(io_error(&entry.path()))?;
        let key = if folder.is_empty() {
            name.to_owned()
        } else {
            format!("{folder}/{name}")
        };
        scenes.insert(key, text);
    }
    Ok(scenes)
}
