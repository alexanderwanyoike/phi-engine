use phi_engine::ProjectSources;
use serde_json::json;

use super::output_folder::{OutputFolder, FILE_LIST};
use super::web_build_error::WebBuildError;

/// The path and size in bytes of each file of a web build. A page uses the sizes to show the
/// download progress.
pub struct FileList {
    files: Vec<(String, u64)>,
}

impl FileList {
    /// Reads the files in the folder, without the file list itself.
    pub fn of(out: &OutputFolder) -> Result<Self, WebBuildError> {
        let files = out
            .files()?
            .into_iter()
            .filter(|path| path != FILE_LIST)
            .map(|path| {
                let file = out.root().join(&path);
                let size = std::fs::metadata(&file)
                    .map_err(WebBuildError::io(file))?
                    .len();
                Ok((path, size))
            })
            .collect::<Result<_, WebBuildError>>()?;
        Ok(Self { files })
    }

    pub fn write(&self, out: &OutputFolder, project: &ProjectSources) -> Result<(), WebBuildError> {
        let files: Vec<_> = self
            .files
            .iter()
            .map(|(path, size)| {
                let mut file = json!({ "path": path, "size": size });
                if let Some(project_path) = path
                    .strip_prefix(super::GAME_FOLDER)
                    .and_then(|path| path.strip_prefix('/'))
                {
                    if project.scenes.contains_key(project_path) {
                        file["kind"] = json!("scene");
                    } else if project.prefabs.contains_key(project_path) {
                        file["kind"] = json!("prefab");
                    }
                }
                file
            })
            .collect();
        out.write_file_list(files)
    }
}
