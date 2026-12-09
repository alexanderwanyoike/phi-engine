use std::path::{Component, Path};

use thiserror::Error;

/// A relative path in the project folder, without `..`, so it cannot point outside the project.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectPath(String);

impl ProjectPath {
    /// Accepts a path with only normal parts. The parts are kept with `/` between them, as in
    /// `phi.toml`.
    pub fn new(path: &str) -> Result<Self, ProjectPathError> {
        let parts = Path::new(path)
            .components()
            .map(|part| match part {
                Component::Normal(name) => name.to_str(),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| ProjectPathError(path.to_owned()))?;
        Ok(Self(parts.join("/")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_path(&self) -> &Path {
        Path::new(&self.0)
    }
}

#[derive(Debug, Error)]
#[error("'{0}' is not a path in the project. Use a relative path without '..'.")]
pub struct ProjectPathError(String);
