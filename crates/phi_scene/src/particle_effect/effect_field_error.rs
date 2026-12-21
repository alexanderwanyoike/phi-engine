use std::fmt;

use serde::de;
use serde_path_to_error::Path;

use super::nearest_name::nearest_name;
use crate::json_path::segments_text;

/// A bad value in an effect file, with the JSON path of the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EffectFieldError {
    path: String,
    message: String,
    /// The error comes from a key that `EffectKey` read, so the path ends with that key. A key
    /// that serde reads from a buffered value, such as a tagged enum, is not in the path.
    key_in_path: bool,
}

impl EffectFieldError {
    pub(crate) fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
            key_in_path: false,
        }
    }

    /// Gives the path of the serde error, which serde does not know when it makes the error.
    pub(crate) fn at(self, path: &Path) -> Self {
        let keep = path
            .iter()
            .len()
            .saturating_sub(usize::from(self.key_in_path));
        Self {
            path: segments_text(path.iter().take(keep)),
            ..self
        }
    }

    /// The error of a value inside the value at `prefix`.
    pub(crate) fn within(self, prefix: &str) -> Self {
        let path = if self.path.is_empty() {
            prefix.to_owned()
        } else if self.path.starts_with('[') {
            format!("{prefix}{}", self.path)
        } else {
            format!("{prefix}.{}", self.path)
        };
        Self { path, ..self }
    }

    pub(crate) fn with_key_in_path(self) -> Self {
        Self {
            key_in_path: true,
            ..self
        }
    }
}

impl fmt::Display for EffectFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}: {}", self.path, self.message)
        }
    }
}

impl std::error::Error for EffectFieldError {}

impl de::Error for EffectFieldError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self::new("", message.to_string())
    }

    fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self {
        let hint = match nearest_name(field, expected) {
            Some(name) => format!("Did you mean \"{name}\"?"),
            None if expected.is_empty() => "Remove it.".to_owned(),
            None => format!("Use one of {}.", quoted(expected)),
        };
        Self::new("", format!("unknown field \"{field}\". {hint}"))
    }
}

fn quoted(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn the_path_of_a_serde_error_quotes_a_key_with_a_dot() {
        let error = serde_path_to_error::deserialize::<_, BTreeMap<String, Vec<u32>>>(
            serde_json::json!({ "spark.trail": [1, "x"] }),
        )
        .unwrap_err();
        let field = EffectFieldError::new("", "a message").at(error.path());
        assert_eq!(field.path, r#"["spark.trail"][1]"#);
    }
}
