use phi_ui::{TextScaleError, UiViewport};
use serde::{Deserialize, Serialize};

use super::short_form::short_form;

/// A text scale that the player can select.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f64")]
pub(super) struct TextScale(pub(super) f32);

impl TryFrom<f32> for TextScale {
    type Error = TextScaleError;

    fn try_from(scale: f32) -> Result<Self, Self::Error> {
        UiViewport::default().set_text_scale(scale)?;
        Ok(Self(scale))
    }
}

impl From<TextScale> for f64 {
    fn from(TextScale(scale): TextScale) -> Self {
        short_form(scale)
    }
}
