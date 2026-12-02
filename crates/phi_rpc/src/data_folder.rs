use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const DATA_FOLDER: &str = ".phi";

/// The folder for local files that Phi makes in a project.
pub fn data_folder(project_dir: &Path) -> PathBuf {
    project_dir.join(DATA_FOLDER)
}

pub fn create_data_folder(project_dir: &Path) -> io::Result<PathBuf> {
    let folder = data_folder(project_dir);
    create_real_folder(&folder)?;
    write_new_file(&folder.join(".gitignore"), b"*\n", false)?;
    Ok(folder)
}

/// Removes a file or link, if it exists. The next file at this path is then new, and not a link
/// to a different place.
pub fn remove_entry(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// Writes a new file in place of any old file or link. A private file is only for its owner.
pub fn write_new_file(path: &Path, contents: &[u8], private: bool) -> io::Result<()> {
    remove_entry(path)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    options.open(path)?.write_all(contents)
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
