use serde::{Deserialize, Serialize};

use crate::{Msaa, RenderLevel, ShadowAtlasSize, ShadowedLightLimit};

/// The quality settings of a game. Individual render effects use these settings
/// when their renderer support is available.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GraphicsSettings {
    pub msaa: Msaa,
    pub fxaa: bool,
    pub shadow_quality: ShadowQuality,
    /// Zero selects the default size for the rendering level.
    pub shadow_atlas_size: ShadowAtlasSize,
    /// Zero selects the default limit for the rendering level.
    pub max_shadowed_point_lights: ShadowedLightLimit,
    /// Zero selects the default limit for the rendering level.
    pub max_shadowed_spot_lights: ShadowedLightLimit,
    pub ambient_occlusion: AmbientOcclusion,
}

impl GraphicsSettings {
    /// Uses FXAA on GPU levels when requested or when four samples are not available.
    pub fn effective_fxaa(self, level: RenderLevel, msaa4_available: bool) -> bool {
        level != RenderLevel::Basic && (self.fxaa || !msaa4_available)
    }
}

/// The quality of shadow filtering.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShadowQuality {
    Off,
    Low,
    #[default]
    High,
}

/// The quality of screen-space ambient occlusion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmbientOcclusion {
    Off,
    Low,
    Medium,
    #[default]
    High,
    Ultra,
}
