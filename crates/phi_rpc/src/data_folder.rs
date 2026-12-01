use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const DATA_FOLDER: &str = ".phi";

/// The folder for local files that Phi makes in a project.
pub fn data_folder(project_dir: &Path) -> PathBuf {
    project_dir.join(DATA_FOLDER)
}

pub fn create_data_folder(project_dir: &Path) -> io::Result<PathBuf> {
    let folder = data_folder(project_dir);
    fs::create_dir_all(&folder)?;
    Ok(folder)
}
