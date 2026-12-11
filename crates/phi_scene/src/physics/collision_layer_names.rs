use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::layer_names::{LayerNames, LayerNamesError};

/// Layer names in bit order, from the first layer to the last.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CollisionLayerNames(LayerNames);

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
        LayerNames::new(names)
            .map(Self)
            .map_err(|error| match error {
                LayerNamesError::Count => CollisionLayerNamesError::Count,
                LayerNamesError::EmptyName => CollisionLayerNamesError::EmptyName,
                LayerNamesError::Duplicate(name) => CollisionLayerNamesError::Duplicate(name),
            })
    }

    pub fn names(&self) -> &[String] {
        self.0.names()
    }

    pub fn bit(&self, name: &str) -> Option<u32> {
        self.0.bit(name)
    }

    /// The bit mask for a list of names, or the first unknown name.
    pub fn bits<'a>(&self, names: &'a [String]) -> Result<u32, &'a str> {
        self.0.bits(names)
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
