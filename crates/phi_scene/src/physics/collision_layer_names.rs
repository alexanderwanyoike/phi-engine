use std::collections::HashSet;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

/// Layer names in bit order, from the first layer to the last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CollisionLayerNames(#[serde(deserialize_with = "valid_names")] pub Vec<String>);

impl CollisionLayerNames {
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

fn valid_names<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let names = Vec::<String>::deserialize(deserializer)?;
    if names.is_empty() || names.len() > 32 {
        return Err(D::Error::custom("physics.layers must have 1 to 32 names"));
    }
    let mut unique = HashSet::new();
    for name in &names {
        if name.trim().is_empty() {
            return Err(D::Error::custom("physics.layers has an empty name"));
        }
        if !unique.insert(name) {
            return Err(D::Error::custom(format!(
                "duplicate physics.layers name {name:?}"
            )));
        }
    }
    Ok(names)
}
