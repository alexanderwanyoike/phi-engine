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

    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(|(path, _)| path.as_str())
    }

    pub fn write(&self, out: &OutputFolder) -> Result<(), WebBuildError> {
        let files: Vec<_> = self
            .files
            .iter()
            .map(|(path, size)| json!({ "path": path, "size": size }))
            .collect();
        out.write(FILE_LIST, json!({ "files": files }).to_string())
    }
}
