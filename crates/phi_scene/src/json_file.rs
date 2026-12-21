use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::json_path::path_text;
use crate::unique_keys_json::duplicate_key;

/// A JSON file error with its original parser error and the field path, when known.
#[derive(Debug, Error)]
#[error("{location}{source}")]
pub struct JsonFileError {
    location: String,
    #[source]
    source: serde_json::Error,
}

/// Reads one JSON file of the project, such as a scene, a prefab or an effect. It refuses a key
/// that an object has two times, and an error gives the JSON path of the field and the line.
///
/// # Errors
///
/// Returns the original JSON parser error as the source, with the path of the field.
pub fn parse_json_file<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, JsonFileError> {
    // A typed parse can read a `Value`, which keeps only the last of two equal keys, so the
    // whole file is checked first. Its error has the path and the line of the file.
    if let Some(source) = duplicate_key(bytes) {
        return Err(JsonFileError {
            location: String::new(),
            source,
        });
    }
    let mut parser = serde_json::Deserializer::from_slice(bytes);
    let value = serde_path_to_error::deserialize(&mut parser).map_err(|error| {
        let path = path_text(error.path());
        let location = if path.is_empty() {
            String::new()
        } else {
            format!("{path}: ")
        };
        JsonFileError {
            location,
            source: error.into_inner(),
        }
    })?;
    parser.end().map_err(|source| JsonFileError {
        location: String::new(),
        source,
    })?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn typed_error(json: &str) -> String {
        parse_json_file::<BTreeMap<String, Vec<u32>>>(json.as_bytes())
            .expect_err("a string is not a number")
            .to_string()
    }

    #[test]
    fn a_typed_error_gives_the_path_in_the_form_of_the_duplicate_key_check() {
        let error = typed_error(r#"{"list": [1, "x"]}"#);
        assert!(error.starts_with("list[1]: invalid type"), "{error}");
        let error = typed_error(r#"{"a.glb": ["x"]}"#);
        assert!(error.starts_with("[\"a.glb\"][0]: invalid type"), "{error}");
    }
}
