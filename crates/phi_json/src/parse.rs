use serde::de::DeserializeOwned;
use thiserror::Error;

use crate::path::known_path;
use crate::unique_keys::{check_keys, KeyCheck};

/// A JSON error with its original parser error and the field path, when known.
#[derive(Debug, Error)]
#[error("{}{source}", if path.is_empty() { String::new() } else { format!("{path}: ") })]
pub struct JsonError {
    path: String,
    #[source]
    source: serde_json::Error,
}

impl JsonError {
    /// The JSON path of the field of the error, such as `params.name`, or an empty text when the
    /// error has no known field.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The kind of the error: syntax, data or the end of the text.
    #[must_use]
    pub fn classify(&self) -> serde_json::error::Category {
        self.source.classify()
    }
}

/// Reads one JSON file of the project, such as a scene, a prefab or an effect, or one JSON
/// message. It refuses a key that an object has two times, and an error gives the JSON path of
/// the field and the line.
///
/// # Errors
///
/// Returns the original JSON parser error as the source, with the path of the field.
pub fn parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, JsonError> {
    // A typed parse can read a `Value`, which keeps only the last of two equal keys, so the
    // whole file is checked first. Its error has the path and the line of the file.
    let check = check_keys(bytes);
    if let Some(KeyCheck::Duplicate(path, source)) = check {
        return Err(JsonError { path, source });
    }
    let value = typed_parse(bytes)?;
    match check {
        Some(KeyCheck::Syntax(source)) => Err(JsonError {
            path: String::new(),
            source,
        }),
        _ => Ok(value),
    }
}

fn typed_parse<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, JsonError> {
    let mut parser = serde_json::Deserializer::from_slice(bytes);
    let value = serde_path_to_error::deserialize(&mut parser).map_err(|error| JsonError {
        path: known_path(error.path()),
        source: error.into_inner(),
    })?;
    parser.end().map_err(|source| JsonError {
        path: String::new(),
        source,
    })?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn typed_error(json: &str) -> String {
        parse::<BTreeMap<String, Vec<u32>>>(json.as_bytes())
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

    #[test]
    fn a_value_that_the_type_ignores_cannot_hide_a_key_two_times() {
        // serde_json skips an ignored number without a range check, so only the duplicate key
        // check reads 1e999 as a number. A map keeps the last value of a key.
        let error = parse::<BTreeMap<String, serde::de::IgnoredAny>>(
            br#"{"z": 1e999, "token": "a", "token": "b"}"#,
        )
        .expect_err("the text is not valid JSON")
        .to_string();
        assert!(error.contains("number out of range"), "{error}");
    }
}
