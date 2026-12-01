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
    create_real_folder(&folder)?;
    fs::write(folder.join(".gitignore"), "*\n")?;
    Ok(folder)
}

/// Creates a folder if necessary. Returns an error if it is a symbolic link or a file, because
/// Phi must not write outside the project.
pub fn create_real_folder(folder: &Path) -> io::Result<()> {
    match fs::create_dir(folder) {
        Err(err) if err.kind() != io::ErrorKind::AlreadyExists => return Err(err),
        _ => {}
    }
    if fs::symlink_metadata(folder)?.is_dir() {
        return Ok(());
    }
    let message = format!("{} is not a normal folder", folder.display());
    Err(io::Error::new(io::ErrorKind::InvalidInput, message))
}
