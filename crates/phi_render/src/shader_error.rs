use std::{fmt, num::NonZeroUsize};

use phi_asset::AssetPath;

/// An error in a game shader, in the original source rather than the generated WGSL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderError {
    pub file: AssetPath,
    pub function: Option<String>,
    pub line: Option<NonZeroUsize>,
    pub column: Option<NonZeroUsize>,
    pub message: String,
}

impl ShaderError {
    pub fn at_file(file: &AssetPath, message: impl Into<String>) -> Self {
        Self {
            file: file.clone(),
            function: None,
            line: None,
            column: None,
            message: message.into(),
        }
    }
}

impl fmt::Display for ShaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file)?;
        if let Some(function) = &self.function {
            write!(f, ": in fn {function}")?;
            if let Some(line) = self.line {
                write!(f, " (line {line})")?;
            }
        } else if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(column) = self.column {
                write!(f, ":{column}")?;
            }
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for ShaderError {}
