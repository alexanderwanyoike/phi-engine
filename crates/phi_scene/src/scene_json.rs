use crate::{parse_json_file, JsonFileError, PrefabDocument, SceneDocument};

/// Reads one scene file and keeps the path of a field that gives an error.
///
/// # Errors
///
/// Returns the original JSON parser error as the source of an invalid scene error.
pub fn parse_scene_json(bytes: &[u8]) -> Result<SceneDocument, JsonFileError> {
    parse_json_file(bytes)
}

/// Reads one prefab file and keeps the path of a field that gives an error.
///
/// # Errors
///
/// Returns the original JSON parser error as the source of an invalid prefab error.
pub fn parse_prefab_json(bytes: &[u8]) -> Result<PrefabDocument, JsonFileError> {
    parse_json_file(bytes)
}
