use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use phi_scene::{check_scene_file, SceneFileError};

use crate::project::ProjectError;

/// Reads the scene files of a project folder: each `.scn` file in the folder of the
/// entry scene. The keys are paths in the project, with `/` between the parts, as in `phi.toml`.
/// A `.scene.json` file in that folder is an error.
pub(crate) fn read_scene_files(
    project_dir: &Path,
    entry_scene: &str,
) -> Result<BTreeMap<String, String>, ProjectError> {
    scene_paths(project_dir, entry_scene)?
        .into_iter()
        .map(|(key, path)| {
            let text = std::fs::read_to_string(&path)
                .map_err(|source| ProjectError::Io { path, source })?;
            Ok((key, text))
        })
        .collect()
}

pub(crate) fn scene_paths(
    project_dir: &Path,
    entry_scene: &str,
) -> Result<BTreeMap<String, PathBuf>, ProjectError> {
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
        scenes.insert(path, entry.path());
    }
    Ok(scenes)
}

/// The folder of the entry scene, as a path in the project. It holds the scene files.
pub(crate) fn scene_folder(entry_scene: &str) -> &str {
    entry_scene
        .rsplit_once('/')
        .map_or("", |(folder, _)| folder)
}
