use std::io;
use std::path::{Path, PathBuf};

use crate::data_folder::{create_data_folder, create_real_folder};

/// The only folder where RPC clients can save images.
#[derive(Debug, Clone)]
pub struct CaptureFolder {
    project_dir: PathBuf,
}

impl CaptureFolder {
    pub fn new(project_dir: impl Into<PathBuf>) -> Self {
        Self {
            project_dir: project_dir.into(),
        }
    }

    /// Returns the path for a new image with this file name.
    pub fn path_for(&self, file_name: &str) -> io::Result<PathBuf> {
        let folder = create_data_folder(&self.project_dir)?.join("captures");
        create_real_folder(&folder)?;
        Ok(folder.join(Path::new(file_name)))
    }
}
