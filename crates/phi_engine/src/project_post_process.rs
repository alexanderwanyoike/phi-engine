use phi_scene::{PostProcessSettings, Tonemap};
use serde::{Deserialize, Serialize};

/// Project-wide post-process overrides. An omitted scene-specific setting keeps the scene value.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ProjectPostProcessSettings {
    pub bloom_enabled: bool,
    pub bloom_threshold: f32,
    pub bloom_intensity: f32,
    pub bloom_knee: f32,
    pub exposure: f32,
    pub saturation: f32,
    pub vibrance: f32,
    pub contrast: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tonemap: Option<Tonemap>,
}

impl ProjectPostProcessSettings {
    pub(crate) fn apply(self, scene: PostProcessSettings) -> PostProcessSettings {
        PostProcessSettings {
            bloom_enabled: self.bloom_enabled,
            bloom_threshold: self.bloom_threshold,
            bloom_intensity: self.bloom_intensity,
            bloom_knee: self.bloom_knee,
            exposure: self.exposure,
            saturation: self.saturation,
            vibrance: self.vibrance,
            contrast: self.contrast,
            tonemap: self.tonemap.unwrap_or(scene.tonemap),
        }
    }
}
