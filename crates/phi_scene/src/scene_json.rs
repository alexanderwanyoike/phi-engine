use thiserror::Error;

use serde::de::DeserializeOwned;

use crate::unique_keys_json::duplicate_key;
use crate::{PrefabDocument, SceneDocument};

/// A scene or prefab JSON error with its original parser error and the field path, when known.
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
    parse_json(bytes)
}

/// Reads one prefab file and keeps the path of a field that gives an error.
///
/// # Errors
///
/// Returns the original JSON parser error as the source of an invalid prefab error.
pub fn parse_prefab_json(bytes: &[u8]) -> Result<PrefabDocument, SceneJsonError> {
    parse_json(bytes)
}

fn parse_json<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, SceneJsonError> {
    // The typed parse reads a `Value` that keeps only the last of two equal keys, so the whole
    // file is checked first. Its error has the path and the line of the file.
    if let Some(source) = duplicate_key(bytes) {
        return Err(SceneJsonError {
            location: String::new(),
            source,
        });
    }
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
