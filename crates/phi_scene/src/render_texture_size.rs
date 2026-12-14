use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The size rule of a named render texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderTextureSize {
    Scale(f32),
    Pixels(u32, u32),
}

#[derive(Debug, thiserror::Error)]
pub enum RenderTextureSizeError {
    #[error("a render texture cannot have both scale and size")]
    ScaleAndSize,
    #[error("render texture scale must be from 0.1 to 2. It is {0}")]
    Scale(f32),
    #[error("render texture size needs two positive pixel dimensions")]
    EmptySize,
}

impl RenderTextureSize {
    pub(crate) fn validate(self) -> Result<Self, RenderTextureSizeError> {
        match self {
            Self::Scale(scale) if !(0.1..=2.0).contains(&scale) => {
                Err(RenderTextureSizeError::Scale(scale))
            }
            Self::Pixels(0, _) | Self::Pixels(_, 0) => Err(RenderTextureSizeError::EmptySize),
            rule => Ok(rule),
        }
    }
}

impl Serialize for RenderTextureSize {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match *self {
            Self::Scale(scale) => map.serialize_entry("scale", &scale)?,
            Self::Pixels(width, height) => map.serialize_entry("size", &[width, height])?,
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for RenderTextureSize {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Table {
            scale: Option<f32>,
            size: Option<[u32; 2]>,
        }
        let table = Table::deserialize(deserializer)?;
        let rule = match (table.scale, table.size) {
            (Some(_), Some(_)) => {
                return Err(serde::de::Error::custom(
                    RenderTextureSizeError::ScaleAndSize,
                ))
            }
            (Some(scale), None) => Self::Scale(scale),
            (None, Some([width, height])) => Self::Pixels(width, height),
            (None, None) => Self::Scale(1.0),
        };
        rule.validate().map_err(serde::de::Error::custom)
    }
}
