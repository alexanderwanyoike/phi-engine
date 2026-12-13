use phi_render::{RenderPreference, RenderSettings};
use phi_scene::ViewLayerNames;
use serde::{Deserialize, Serialize};

/// The [render] table of phi.toml.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectRenderSettings {
    pub level: RenderPreference,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub screen_effects: Vec<phi_scene::MaterialPath>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_material: Option<phi_scene::MaterialPath>,
    pub view_layers: ViewLayerNames,
}

impl ProjectRenderSettings {
    pub(crate) fn settings(&self) -> RenderSettings {
        RenderSettings { level: self.level }
    }
}
