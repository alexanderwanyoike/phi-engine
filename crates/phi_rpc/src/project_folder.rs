use std::io;
use std::path::PathBuf;

use crate::data_folder::{create_data_folder, create_real_folder, remove_entry};

/// The project folder. RPC clients can save images only in its capture folder.
#[derive(Debug, Clone)]
pub struct ProjectFolder {
    project_dir: PathBuf,
}

impl ProjectFolder {
    pub fn new(project_dir: impl Into<PathBuf>) -> Self {
        Self {
            project_dir: project_dir.into(),
        }
    }

    /// Returns an empty path in the folder for an image with this file name.
    pub fn capture_path(&self, file_name: &str) -> io::Result<PathBuf> {
        if !is_safe_name(file_name) {
            let message = format!(
                "'{file_name}' is not a capture name. Use letters, digits, '-' and '_', then '.png'."
            );
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        let folder = create_data_folder(&self.project_dir)?.join("captures");
        create_real_folder(&folder)?;
        let path = folder.join(file_name);
        // The image must not go through an old link to a different place.
        remove_entry(&path)?;
        Ok(path)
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
