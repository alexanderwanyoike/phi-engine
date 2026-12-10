use std::collections::HashSet;

use serde::Serialize;

/// Names in bit order, from layer 0 to layer 31.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct LayerNames(Vec<String>);

#[derive(Debug)]
pub(crate) enum LayerNamesError {
    Count,
    EmptyName,
    Duplicate(String),
}

impl LayerNames {
    pub(crate) fn new(names: Vec<String>) -> Result<Self, LayerNamesError> {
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

    pub(crate) fn names(&self) -> &[String] {
        &self.0
    }

    pub(crate) fn bit(&self, name: &str) -> Option<u32> {
        let index = self.0.iter().position(|candidate| candidate == name)?;
        1_u32.checked_shl(index as u32)
    }

    pub(crate) fn bits<'a>(&self, names: &'a [String]) -> Result<u32, &'a str> {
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
