use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use phi_scene::SceneDocument;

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
            return Err(invalid_input(format!(
                "'{file_name}' is not a capture name. Use letters, digits, '-' and '_', then '.png'."
            )));
        }
        // An MCP client can run in a different folder, so give it an absolute path.
        let project_dir = std::path::absolute(&self.project_dir)?;
        let folder = create_data_folder(&project_dir)?.join("captures");
        create_real_folder(&folder)?;
        let path = folder.join(file_name);
        // The image must not go through an old link to a different place.
        remove_entry(&path)?;
        Ok(path)
    }
}

/// Larger scene files are probably a mistake, and they could use too much memory.
const MAX_SCENE_BYTES: u64 = 16 * 1024 * 1024;

impl ProjectFolder {
    /// Reads a scene from a normal file in the project. `path` is relative to the project.
    pub fn read_scene(&self, path: &Path) -> io::Result<SceneDocument> {
        // Check the path before Phi uses it, so that a client cannot test for files outside.
        if !path.components().all(|part| matches!(part, Component::Normal(_))) {
            return Err(invalid_input(format!(
                "'{}' is not a path in the project. Use a relative path without '..'.",
                path.display()
            )));
        }
        let root = fs::canonicalize(&self.project_dir)?;
        let file = fs::canonicalize(root.join(path))?;
        let metadata = fs::metadata(&file)?;
        if !file.starts_with(&root) || !metadata.is_file() {
            return Err(invalid_input(format!(
                "'{}' is not a normal file in the project",
                path.display()
            )));
        }
        if metadata.len() > MAX_SCENE_BYTES {
            return Err(invalid_input(format!(
                "'{}' is larger than {MAX_SCENE_BYTES} bytes",
                path.display()
            )));
        }
        let mut json = Vec::new();
        File::open(&file)?
            .take(MAX_SCENE_BYTES)
            .read_to_end(&mut json)?;
        serde_json::from_slice(&json).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }
}

fn invalid_input(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

/// Permits one file name with a short list of characters. It cannot contain a folder.
fn is_safe_name(file_name: &str) -> bool {
    file_name.strip_suffix(".png").is_some_and(|stem| {
        !stem.is_empty()
            && stem
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            && !is_windows_device(stem)
    })
}

/// Windows opens a device, not a file, for these names, also with an extension.
fn is_windows_device(stem: &str) -> bool {
    let stem = stem.to_ascii_uppercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix)
            .is_some_and(|digit| digit.len() == 1 && digit != "0" && digit.chars().all(|c| c.is_ascii_digit()))
    };
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numbered("COM") || numbered("LPT")
}
