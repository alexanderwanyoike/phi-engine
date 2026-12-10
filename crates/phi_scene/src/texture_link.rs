use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer, Handle};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{Image, SceneError};

/// A texture used by a live material in the same asset store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureLink {
    Image(Handle<Image>),
}

/// An image file or a texture label in a glTF model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexturePath(AssetPath);

impl TexturePath {
    /// Makes an image link from a project path.
    ///
    /// # Errors
    /// Returns an error for an invalid path, a non-image type or an invalid texture label.
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        let valid = match path.kind()? {
            AssetKind::Image => path.label().is_none(),
            AssetKind::Model => path.label().is_some_and(|label| {
                label
                    .strip_prefix("Texture")
                    .and_then(|index| index.parse::<u32>().ok())
                    .is_some_and(|index| label == format!("Texture{index}"))
            }),
            _ => false,
        };
        if !valid {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    /// The path and optional glTF texture label.
    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }

    pub(crate) fn from_runtime(
        link: TextureLink,
        server: Option<&AssetServer>,
    ) -> Result<Self, SceneError> {
        let TextureLink::Image(handle) = link;
        let path = server
            .and_then(|server| server.path(handle))
            .ok_or(SceneError::UnknownImageHandle(handle.id()))?;
        Ok(Self::new(&path.to_string())?)
    }
}

impl Serialize for TexturePath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for TexturePath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
