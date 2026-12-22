use phi_render::RenderPreference;
use serde::{Deserialize, Serialize};

/// The `[render]` table of the settings file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlayerRenderSettings {
    pub(super) level: Option<RenderPreference>,
}
