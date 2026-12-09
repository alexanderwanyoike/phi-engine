use thiserror::Error;

use crate::SceneDocument;

/// A scene JSON error with its original parser error and the field path, when known.
#[derive(Debug, Error)]
#[error("{location}{source}")]
pub struct SceneJsonError {
    location: String,
    #[source]
    source: serde_json::Error,
}

/// Reads one scene file and keeps the path of a field that gives an error.
///
/// # Errors
///
/// Returns the original JSON parser error as the source of an invalid scene error.
pub fn parse_scene_json(bytes: &[u8]) -> Result<SceneDocument, SceneJsonError> {
    let mut parser = serde_json::Deserializer::from_slice(bytes);
    let scene = serde_path_to_error::deserialize(&mut parser).map_err(|error| {
        let path = error.path();
        let location = if path.iter().next().is_some() {
            format!("{path}: ")
        } else {
            String::new()
        };
        SceneJsonError {
            location,
            source: error.into_inner(),
        }
    })?;
    parser.end().map_err(|source| SceneJsonError {
        location: String::new(),
        source,
    })?;
    Ok(scene)
}
