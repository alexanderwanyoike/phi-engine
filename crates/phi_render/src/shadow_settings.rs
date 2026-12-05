use serde::{Deserialize, Serialize};

/// Zero selects the default for the rendering level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct ShadowAtlasSize(u32);

impl ShadowAtlasSize {
    pub const ALLOWED: [u32; 6] = [0, 256, 512, 1024, 2048, 4096];
}

#[derive(Debug, thiserror::Error)]
#[error("shadow_atlas_size must be zero or a power of two from 256 to 4096, got {0}")]
pub struct InvalidShadowAtlasSize(u32);

impl TryFrom<u32> for ShadowAtlasSize {
    type Error = InvalidShadowAtlasSize;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if Self::ALLOWED.contains(&value) {
            Ok(Self(value))
        } else {
            Err(InvalidShadowAtlasSize(value))
        }
    }
}

impl From<ShadowAtlasSize> for u32 {
    fn from(value: ShadowAtlasSize) -> Self {
        value.0
    }
}

/// Zero selects the default for the rendering level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct ShadowedLightLimit(u32);

impl ShadowedLightLimit {
    pub const MAX: u32 = 8;
}

#[derive(Debug, thiserror::Error)]
#[error("shadowed light limit must be from 0 to 8, got {0}")]
pub struct InvalidShadowedLightLimit(u32);

impl TryFrom<u32> for ShadowedLightLimit {
    type Error = InvalidShadowedLightLimit;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value <= Self::MAX {
            Ok(Self(value))
        } else {
            Err(InvalidShadowedLightLimit(value))
        }
    }
}

impl From<ShadowedLightLimit> for u32 {
    fn from(value: ShadowedLightLimit) -> Self {
        value.0
    }
}
