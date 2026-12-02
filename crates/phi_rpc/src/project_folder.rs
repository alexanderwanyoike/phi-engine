use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use phi_scene::SceneDocument;

use crate::data_folder::{create_data_folder, create_real_folder, write_new_file};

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

    /// Saves a PNG image with this file name in the capture folder, and returns its path.
    pub fn save_capture(&self, file_name: &str, png: &[u8]) -> io::Result<PathBuf> {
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
        // A new file never goes through a link, also one that appears after an old one is removed.
        write_new_file(&path, png, false)?;
        Ok(path)
    }
}

/// A larger scene file could use too much memory.
const MAX_SCENE_BYTES: u64 = 16 * 1024 * 1024;

impl ProjectFolder {
    /// Reads a scene from a normal file in the project. `path` is relative to the project.
    pub fn read_scene(&self, path: &Path) -> io::Result<SceneDocument> {
        // Check the path before Phi uses it, so that a client cannot test for files outside.
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(invalid_input(format!(
                "'{}' is not a path in the project. Use a relative path without '..'.",
                path.display()
            )));
        }
        let root = fs::canonicalize(&self.project_dir)?;
        // Give the same error for each failure here, so that a link does not show what is outside.
        let not_found = || {
            invalid_input(format!(
                "'{}' is not a normal file in the project",
                path.display()
            ))
        };
        let file = fs::canonicalize(root.join(path)).map_err(|_| not_found())?;
        if !file.starts_with(&root) {
            return Err(not_found());
        }
        // Do not wait if the file is now a FIFO, and check the file that is open.
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
        let open = options.open(&file).map_err(|_| not_found())?;
        let metadata = open.metadata()?;
        if !metadata.is_file() {
            return Err(not_found());
        }
        if metadata.len() > MAX_SCENE_BYTES {
            return Err(invalid_input(format!(
                "'{}' is larger than {MAX_SCENE_BYTES} bytes",
                path.display()
            )));
        }
        let mut json = Vec::new();
        open.take(MAX_SCENE_BYTES).read_to_end(&mut json)?;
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
            .is_some_and(|digit| digit.len() == 1 && digit.chars().all(|c| c.is_ascii_digit()))
    };
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numbered("COM") || numbered("LPT")
}
