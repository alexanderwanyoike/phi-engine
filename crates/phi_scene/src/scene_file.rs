use thiserror::Error;

/// The extension of a scene file. Scene files are JSON.
pub(crate) const SCENE_EXTENSION: &str = ".scn";
/// The extension that scene files had before `.scn`. Phi does not read it.
pub(crate) const OLD_SCENE_EXTENSION: &str = ".scene.json";

/// Accepts a path that ends in the extension of a scene file.
pub fn check_scene_file(path: &str) -> Result<(), SceneFileError> {
    if let Some(stem) = path.strip_suffix(OLD_SCENE_EXTENSION) {
        return Err(SceneFileError::OldExtension {
            path: path.to_owned(),
            new_path: format!("{stem}{SCENE_EXTENSION}"),
        });
    }
    if path.ends_with(SCENE_EXTENSION) {
        Ok(())
    } else {
        Err(SceneFileError::NotAScene(path.to_owned()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SceneFileError {
    #[error(
        "the scene file {path} has the old extension {OLD_SCENE_EXTENSION}. Rename it to \
         {new_path}. Phi reads only {SCENE_EXTENSION} scene files"
    )]
    OldExtension { path: String, new_path: String },
    #[error("'{0}' is not a scene file. The name of a scene file ends in {SCENE_EXTENSION}")]
    NotAScene(String),
}
