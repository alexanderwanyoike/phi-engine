use std::fs;
use std::io;
use std::path::PathBuf;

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

    /// Returns an empty path in the folder for an image with this file name.
    pub fn path_for(&self, file_name: &str) -> io::Result<PathBuf> {
        if !is_safe_name(file_name) {
            let message = format!(
                "'{file_name}' is not a capture name. Use letters, digits, '-' and '_', then '.png'."
            );
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        let folder = create_data_folder(&self.project_dir)?.join("captures");
        create_real_folder(&folder)?;
        let path = folder.join(file_name);
        // Remove an old file or link, so that the image does not go through a link to a
        // different place.
        match fs::remove_file(&path) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(path),
        }
    }
}

/// Permits one file name with a short list of characters. It cannot contain a folder.
fn is_safe_name(file_name: &str) -> bool {
    file_name.strip_suffix(".png").is_some_and(|stem| {
        !stem.is_empty()
            && stem
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}
