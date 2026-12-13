use serde::Deserialize;

use crate::{
    AmbientOcclusion, GraphicsSettings, Msaa, ShadowAtlasSize, ShadowQuality, ShadowedLightLimit,
};

/// Changes only the specified graphics settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphicsPatch {
    pub msaa: Option<Msaa>,
    pub fxaa: Option<bool>,
    pub cel_lighting: Option<bool>,
    pub shadow_quality: Option<ShadowQuality>,
    pub shadow_atlas_size: Option<ShadowAtlasSize>,
    pub max_shadowed_point_lights: Option<ShadowedLightLimit>,
    pub max_shadowed_spot_lights: Option<ShadowedLightLimit>,
    pub ambient_occlusion: Option<AmbientOcclusion>,
}

impl GraphicsPatch {
    pub fn apply(&self, settings: &mut GraphicsSettings) {
        settings.msaa = self.msaa.unwrap_or(settings.msaa);
        settings.fxaa = self.fxaa.unwrap_or(settings.fxaa);
        settings.cel_lighting = self.cel_lighting.unwrap_or(settings.cel_lighting);
        settings.shadow_quality = self.shadow_quality.unwrap_or(settings.shadow_quality);
        settings.shadow_atlas_size = self.shadow_atlas_size.unwrap_or(settings.shadow_atlas_size);
        settings.max_shadowed_point_lights = self
            .max_shadowed_point_lights
            .unwrap_or(settings.max_shadowed_point_lights);
        settings.max_shadowed_spot_lights = self
            .max_shadowed_spot_lights
            .unwrap_or(settings.max_shadowed_spot_lights);
        settings.ambient_occlusion = self.ambient_occlusion.unwrap_or(settings.ambient_occlusion);
    }
}
