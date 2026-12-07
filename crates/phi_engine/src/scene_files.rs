use std::collections::BTreeMap;
use std::path::Path;

use phi_scene::{check_scene_file, SceneFileError};

use crate::project::ProjectError;

/// Reads the scene files of a project folder: each `.scn` file in the folder of the
/// entry scene. The keys are paths in the project, with `/` between the parts, as in `phi.toml`.
/// A `.scene.json` file in that folder is an error.
pub(crate) fn read_scene_files(
    project_dir: &Path,
    entry_scene: &str,
) -> Result<BTreeMap<String, String>, ProjectError> {
    let folder = scene_folder(entry_scene);
    let folder_path = project_dir.join(folder);
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Io { path, source }
    };
    let key = |name: &str| {
        if folder.is_empty() {
            name.to_owned()
        } else {
            format!("{folder}/{name}")
        }
    };

    let mut scenes = BTreeMap::new();
    for entry in std::fs::read_dir(&folder_path).map_err(io_error(&folder_path))? {
        let entry = entry.map_err(io_error(&folder_path))?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let path = key(name);
        match check_scene_file(&path) {
            Ok(()) => {}
            Err(SceneFileError::NotAScene(_)) => continue,
            Err(error) => return Err(error.into()),
        }
        let text = std::fs::read_to_string(entry.path()).map_err(io_error(&entry.path()))?;
        scenes.insert(path, text);
    }
    Ok(scenes)
}

/// The folder of the entry scene, as a path in the project. It holds the scene files.
pub(crate) fn scene_folder(entry_scene: &str) -> &str {
    entry_scene
        .rsplit_once('/')
        .map_or("", |(folder, _)| folder)
}
