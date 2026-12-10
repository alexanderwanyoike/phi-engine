use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{RenderTextureSize, RenderTextureSizeError};

/// A project-local render texture ID. IDs follow the sorted names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderTextureId(u16);

impl RenderTextureId {
    /// The index of the texture in the list of sorted names.
    pub fn index(self) -> u16 {
        self.0
    }
}

/// The render textures declared in a project.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RenderTextures {
    entries: Vec<(String, RenderTextureSize)>,
}

#[derive(Debug, thiserror::Error)]
pub enum RenderTexturesError {
    #[error("render_textures has an empty name")]
    EmptyName,
    #[error("render_textures has more than 65536 names")]
    Count,
    #[error("render texture {name:?}: {source}")]
    Size {
        name: String,
        #[source]
        source: RenderTextureSizeError,
    },
}

impl RenderTextures {
    /// Gives each declared name a stable ID in sorted order.
    ///
    /// # Errors
    /// Returns an error for invalid names, sizes or too many textures.
    pub fn new(textures: BTreeMap<String, RenderTextureSize>) -> Result<Self, RenderTexturesError> {
        if textures.len() > usize::from(u16::MAX) + 1 {
            return Err(RenderTexturesError::Count);
        }
        for (name, &rule) in &textures {
            if name.trim().is_empty() {
                return Err(RenderTexturesError::EmptyName);
            }
            rule.validate()
                .map_err(|source| RenderTexturesError::Size {
                    name: name.clone(),
                    source,
                })?;
        }
        Ok(Self {
            entries: textures.into_iter().collect(),
        })
    }

    /// Finds the ID and size rule by the project name.
    pub fn get(&self, name: &str) -> Option<(RenderTextureId, RenderTextureSize)> {
        let index = self
            .entries
            .binary_search_by(|(entry, _)| entry.as_str().cmp(name))
            .ok()?;
        Some((RenderTextureId(index as u16), self.entries[index].1))
    }

    /// Finds the project name and size rule of an ID.
    pub fn by_id(&self, id: RenderTextureId) -> Option<(&str, RenderTextureSize)> {
        self.entries
            .get(usize::from(id.0))
            .map(|(name, rule)| (name.as_str(), *rule))
    }

    /// Gives the declared textures in ID order.
    pub fn iter(&self) -> impl Iterator<Item = (RenderTextureId, &str, RenderTextureSize)> + '_ {
        self.entries
            .iter()
            .enumerate()
            .map(|(index, (name, rule))| (RenderTextureId(index as u16), name.as_str(), *rule))
    }
}

impl Serialize for RenderTextures {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.entries.iter().map(|(name, rule)| (name, rule)))
    }
}

impl<'de> Deserialize<'de> for RenderTextures {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(BTreeMap::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
