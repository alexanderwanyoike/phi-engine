use phi_ui::UiViewport;
use serde::{Deserialize, Serialize};

use super::text_scale::TextScale;

/// The `[ui]` table of the settings file.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlayerUiSettings {
    text_scale: Option<TextScale>,
}

impl PlayerUiSettings {
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn apply(&self, viewport: &mut UiViewport) {
        if let Some(TextScale(scale)) = self.text_scale {
            viewport.text_scale = scale;
        }
    }
}

impl From<&UiViewport> for PlayerUiSettings {
    fn from(viewport: &UiViewport) -> Self {
        Self {
            text_scale: Some(TextScale(viewport.text_scale)),
        }
    }
}
