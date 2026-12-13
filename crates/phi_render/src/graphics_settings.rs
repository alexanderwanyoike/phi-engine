use serde::{Deserialize, Serialize};

use crate::{Msaa, RenderLevel, ShadowAtlasSize, ShadowedLightLimit};

/// The quality settings of a game. Individual render effects use these settings
/// when their renderer support is available.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GraphicsSettings {
    pub msaa: Msaa,
    pub fxaa: bool,
    pub cel_lighting: bool,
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
    /// Full uses screen-space AO only when the adapter can write all depth mips.
    pub fn effective_ambient_occlusion(
        self,
        level: RenderLevel,
        available: bool,
    ) -> AmbientOcclusion {
        if level == RenderLevel::Full && available {
            self.ambient_occlusion
        } else {
            AmbientOcclusion::Off
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fxaa_falls_back_only_on_gpu_levels_without_four_sample_msaa() {
        let mut settings = GraphicsSettings::default();
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            assert!(!settings.effective_fxaa(level, true));
            assert!(settings.effective_fxaa(level, false));
        }
        settings.msaa = Msaa::Off;
        assert!(!settings.effective_fxaa(RenderLevel::Standard, true));
        assert!(settings.effective_fxaa(RenderLevel::Standard, false));
        settings.fxaa = true;
        assert!(settings.effective_fxaa(RenderLevel::Standard, true));
        assert!(!settings.effective_fxaa(RenderLevel::Basic, false));
    }
}
