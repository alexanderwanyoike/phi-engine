use std::fmt;
use std::ops::Range;

use phi_json::segments_text;
use phi_names::known_names_hint;
use serde::de;
use serde_path_to_error::Path;

/// A bad name or value in `phi.toml`, with its path and the place of its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ManifestFieldError {
    pub(crate) path: String,
    pub(crate) message: String,
    pub(crate) span: Option<Range<usize>>,
    /// The error comes from a key that `ManifestKey` read, so the path ends with that key.
    key_in_path: bool,
}

impl ManifestFieldError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            path: String::new(),
            message: message.into(),
            span: None,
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

    /// The innermost text with a place gives the place of the error.
    pub(crate) fn or_span(self, span: Option<Range<usize>>) -> Self {
        Self {
            span: self.span.or(span),
            ..self
        }
    }

    pub(crate) fn with_key_in_path(self) -> Self {
        Self {
            key_in_path: true,
            ..self
        }
    }
}

impl fmt::Display for ManifestFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ManifestFieldError {}

impl de::Error for ManifestFieldError {
    fn custom<T: fmt::Display>(message: T) -> Self {
        Self::new(message.to_string())
    }

    fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self {
        let hint = known_names_hint(field, expected, "It has no names.");
        Self::new(format!("unknown name \"{field}\". {hint}"))
    }
}
