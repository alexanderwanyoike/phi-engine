use std::collections::HashSet;

use serde::Serialize;

/// Names in bit order, from layer 0 to layer 31.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct LayerNames(Vec<String>);

#[derive(Debug, thiserror::Error)]
pub enum LayerNamesError {
    #[error("a layer list needs 1 to 32 names")]
    Count,
    #[error("a layer list has an empty name")]
    EmptyName,
    #[error("duplicate layer name {0:?}")]
    Duplicate(String),
}

impl LayerNames {
    /// Makes a list of names in bit order.
    ///
    /// # Errors
    /// Returns an error for an empty list, too many names, or an empty or duplicate name.
    pub fn new(names: Vec<String>) -> Result<Self, LayerNamesError> {
        if names.is_empty() || names.len() > 32 {
            return Err(LayerNamesError::Count);
        }
        let mut unique = HashSet::new();
        for name in &names {
            if name.trim().is_empty() {
                return Err(LayerNamesError::EmptyName);
            }
            if !unique.insert(name) {
                return Err(LayerNamesError::Duplicate(name.clone()));
            }
        }
        Ok(Self(names))
    }

    /// Gives the names in bit order.
    pub fn names(&self) -> &[String] {
        &self.0
    }

    /// Gives the bit of a known name.
    pub fn bit(&self, name: &str) -> Option<u32> {
        let index = self.0.iter().position(|candidate| candidate == name)?;
        1_u32.checked_shl(index as u32)
    }

    /// Gives the mask of the named layers.
    ///
    /// # Errors
    /// Returns the first unknown name.
    pub fn bits<'a>(&self, names: &'a [String]) -> Result<u32, &'a str> {
        names.iter().try_fold(0, |bits, name| {
            self.bit(name).map(|bit| bits | bit).ok_or(name.as_str())
        })
    }
}

impl Default for LayerNames {
    fn default() -> Self {
        Self(vec!["default".to_owned()])
    }
}
