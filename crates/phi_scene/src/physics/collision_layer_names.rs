use std::collections::HashSet;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

/// Layer names in bit order, from the first layer to the last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CollisionLayerNames(Vec<String>);

#[derive(Debug, thiserror::Error)]
pub enum CollisionLayerNamesError {
    #[error("physics.layers must have 1 to 32 names")]
    Count,
    #[error("physics.layers has an empty name")]
    EmptyName,
    #[error("duplicate physics.layers name {0:?}")]
    Duplicate(String),
}

impl CollisionLayerNames {
    pub fn new(names: Vec<String>) -> Result<Self, CollisionLayerNamesError> {
        if names.is_empty() || names.len() > 32 {
            return Err(CollisionLayerNamesError::Count);
        }
        let mut unique = HashSet::new();
        for name in &names {
            if name.trim().is_empty() {
                return Err(CollisionLayerNamesError::EmptyName);
            }
            if !unique.insert(name) {
                return Err(CollisionLayerNamesError::Duplicate(name.clone()));
            }
        }
        Ok(Self(names))
    }

    pub fn names(&self) -> &[String] {
        &self.0
    }

    pub fn bit(&self, name: &str) -> Option<u32> {
        let index = self.0.iter().position(|candidate| candidate == name)?;
        1_u32.checked_shl(index as u32)
    }

    /// The bit mask for a list of names, or the first unknown name.
    pub fn bits<'a>(&self, names: &'a [String]) -> Result<u32, &'a str> {
        names.iter().try_fold(0, |bits, name| {
            self.bit(name).map(|bit| bits | bit).ok_or(name.as_str())
        })
    }
}

impl Default for CollisionLayerNames {
    fn default() -> Self {
        Self(vec!["default".to_owned()])
    }
}

impl<'de> Deserialize<'de> for CollisionLayerNames {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::CollisionLayerNames;

    #[test]
    fn the_constructor_checks_programmatic_layer_names() {
        for invalid in [
            vec![],
            vec!["".to_owned()],
            vec!["world".to_owned(), "world".to_owned()],
            (0..33).map(|index| index.to_string()).collect(),
        ] {
            assert!(CollisionLayerNames::new(invalid).is_err());
        }
        let names = CollisionLayerNames::new(vec!["world".to_owned(), "props".to_owned()]).unwrap();
        assert_eq!(names.names(), &["world", "props"]);
        assert_eq!(names.bit("props"), Some(2));
    }
}
