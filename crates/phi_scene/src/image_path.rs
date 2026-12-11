use phi_asset::{AssetKind, AssetPath, AssetPathError};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A PNG or JPEG file named by a sprite in a scene or prefab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePath(AssetPath);

impl ImagePath {
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        if path.kind()? != AssetKind::Image || path.label().is_some() {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }
}

impl AsRef<AssetPath> for ImagePath {
    fn as_ref(&self) -> &AssetPath {
        self.asset_path()
    }
}

impl TryFrom<&str> for ImagePath {
    type Error = AssetPathError;

    fn try_from(path: &str) -> Result<Self, Self::Error> {
        Self::new(path)
    }
}

impl Serialize for ImagePath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for ImagePath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
