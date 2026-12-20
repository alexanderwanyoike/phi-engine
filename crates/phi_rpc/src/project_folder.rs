use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

use phi_scene::{
    check_scene_file, parse_prefab_json, parse_scene_json, PrefabDocument, ProjectPath,
    SceneDocument,
};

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

    /// Inspects a model and its local buffers in this project's assets folder.
    /// # Errors
    /// Returns an error if the model path, file, or a required buffer is invalid.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn inspect_model(
        &self,
        path: &str,
    ) -> Result<phi_scene::ModelReport, phi_asset::AssetError> {
        use phi_asset::{read_project_asset, AssetError, AssetKind, AssetPath};

        let asset = AssetPath::new(path).map_err(|error| AssetError::Parse {
            path: path.to_owned(),
            kind: AssetKind::Model,
            cause: error.to_string(),
        })?;
        if asset.label().is_some() || asset.kind() != Ok(AssetKind::Model) {
            return Err(AssetError::WrongType {
                path: path.to_owned(),
            });
        }
        let bytes = read_project_asset(&self.project_dir, &asset)?;
        phi_scene::inspect_gltf_with_reader(&bytes, &asset, |dependency| {
            read_project_asset(&self.project_dir, dependency)
        })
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

/// A larger scene or prefab file could use too much memory.
const MAX_SCENE_BYTES: u64 = 16 * 1024 * 1024;

impl ProjectFolder {
    /// Reads a scene from a normal `.scn` file in the project.
    pub fn read_scene(&self, path: &ProjectPath) -> io::Result<SceneDocument> {
        check_scene_file(path.as_str()).map_err(|error| invalid_input(error.to_string()))?;
        let json = self.read_file(path)?;
        parse_scene_json(&json).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }

    /// Reads a prefab from a normal file in the project.
    pub fn read_prefab(&self, path: &ProjectPath) -> io::Result<PrefabDocument> {
        let json = self.read_file(path)?;
        parse_prefab_json(&json).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }

    /// Reads a normal file in the project that is not larger than a scene file can be.
    fn read_file(&self, path: &ProjectPath) -> io::Result<Vec<u8>> {
        let path = path.as_path();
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
        Ok(json)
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
