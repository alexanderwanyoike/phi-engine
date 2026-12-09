use std::fmt;

use phi_asset::{AssetKind, AssetPath, AssetPathError};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A glTF file or an explicit scene of that file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModelPath(AssetPath);

impl ModelPath {
    /// Accepts a model file and an optional scene label.
    /// # Errors
    /// Returns an error for a path of another format or label.
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let path = AssetPath::new(path)?;
        let valid_label = path.label().is_none_or(|label| {
            label
                .strip_prefix("Scene")
                .and_then(|index| index.parse::<u32>().ok())
                .is_some_and(|index| label == format!("Scene{index}"))
        });
        if path.kind()? != AssetKind::Model || !valid_label {
            return Err(AssetPathError::WrongType(path.to_string()));
        }
        Ok(Self(path))
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }
}

impl fmt::Display for ModelPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, formatter)
    }
}

impl Serialize for ModelPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for ModelPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}
