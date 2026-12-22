use std::fmt;
use std::ops::Range;

use crate::project::MANIFEST_FILE;

/// A bad name, value or text in `phi.toml`, with the line where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    line: Option<usize>,
    /// The table path of the bad name or value, empty at the top level.
    path: String,
    message: String,
}

impl ManifestError {
    pub(crate) fn new(text: &str, span: Option<Range<usize>>, path: String, message: &str) -> Self {
        let line = span.map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1);
        Self {
            line,
            path,
            message: message.to_owned(),
        }
    }
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(MANIFEST_FILE)?;
        if let Some(line) = self.line {
            write!(f, " line {line}")?;
        }
        if !self.path.is_empty() {
            write!(f, ": {}", self.path)?;
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for ManifestError {}
