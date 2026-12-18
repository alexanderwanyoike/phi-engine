use std::fmt;

use serde::de;
use serde_path_to_error::{Path, Segment};

use super::nearest_name::nearest_name;

/// A bad value in an effect file, with the JSON path of the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectFieldError {
    path: String,
    message: String,
    /// The unknown key of an object. `serde_path_to_error` puts it in the path when it reads the
    /// object, but not when serde reads a buffered value such as a tagged enum.
    unknown_key: Option<String>,
}

impl EffectFieldError {
    pub(crate) fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
            unknown_key: None,
        }
    }

    /// Gives the path of the serde error, which serde does not know when it makes the error.
    pub(crate) fn at(self, path: &Path) -> Self {
        let ends_with_key = match (path.iter().next_back(), &self.unknown_key) {
            (Some(Segment::Map { key }), Some(unknown)) => key == unknown,
            _ => false,
        };
        let keep = path.iter().len() - usize::from(ends_with_key);
        let mut text = String::new();
        for segment in path.iter().take(keep) {
            if !text.is_empty() && !matches!(segment, Segment::Seq { .. }) {
                text.push('.');
            }
            text.push_str(&segment.to_string());
        }
        Self { path: text, ..self }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn message(&self) -> &str {
        &self.message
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
        Self {
            unknown_key: Some(field.to_owned()),
            ..Self::new("", format!("unknown field \"{field}\". {hint}"))
        }
    }
}

fn quoted(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("\"{name}\""))
        .collect::<Vec<_>>()
        .join(", ")
}
